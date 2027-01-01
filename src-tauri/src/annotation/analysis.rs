//! Summary statistics of the annotations, for the Analysis page

use std::collections::{BTreeMap, HashMap, HashSet};

use ontolius::common::hpo::PHENOTYPIC_ABNORMALITY;
use ontolius::ontology::{csr::FullCsrOntology, TaxonomyWalk, OntologyTerms};
use ontolius::term::MinimalTerm;
use ontolius::TermId;
use serde::Serialize;

use super::maxo_annotation::MaxoAnnotation;

/// One bar: a term and how often it is annotated
#[derive(Serialize)]
pub struct TermCount {
    pub id: String,
    pub label: String,
    pub count: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemCount {
    pub id: String,
    pub label: String,
    pub annotations: usize,
    pub annotated_terms: usize,
    pub total_terms: usize,
}

/// Annotations that use a MAxO term or any of its descendants
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    pub id: String,
    pub label: String,
    pub annotations: usize,
    pub hpo_terms: usize,
    pub maxo_terms: usize,
    pub children: Vec<Category>,
}

/// For each annotated MAxO term, the HPO term of each of its annotations
type Rows = HashMap<TermId, Vec<TermId>>;

/// The category of `id`, or None if nothing at or below it is annotated.
/// Also returns the annotated MAxO terms of the category. A term with several
/// parents appears under each of them.
fn category(
    id: &TermId,
    children_of: &dyn Fn(&TermId) -> Vec<TermId>,
    label_of: &dyn Fn(&TermId) -> String,
    rows: &Rows,
) -> Option<(Category, HashSet<TermId>)> {
    let mut used: HashSet<TermId> = HashSet::new();
    let mut children = Vec::new();
    for child in children_of(id) {
        if let Some((node, below)) = category(&child, children_of, label_of, rows) {
            children.push(node);
            used.extend(below);
        }
    }
    if let Some(own) = rows.get(id) {
        used.insert(id.clone());
        // so that the subcategories account for the whole category
        if !children.is_empty() {
            children.push(Category {
                id: id.to_string(),
                label: "(used directly)".to_string(),
                annotations: own.len(),
                hpo_terms: own.iter().collect::<HashSet<_>>().len(),
                maxo_terms: 1,
                children: Vec::new(),
            });
        }
    }
    if used.is_empty() {
        return None;
    }
    children.sort_by(|a, b| b.annotations.cmp(&a.annotations).then_with(|| a.label.cmp(&b.label)));
    let hpo: HashSet<&TermId> = used.iter().flat_map(|t| &rows[t]).collect();
    let node = Category {
        id: id.to_string(),
        label: label_of(id),
        annotations: used.iter().map(|t| rows[t].len()).sum(),
        hpo_terms: hpo.len(),
        maxo_terms: used.len(),
        children,
    };
    Some((node, used))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Analysis {
    pub n_annotations: usize,
    /// number of different HPO terms with at least one annotation
    pub n_hpo_terms: usize,
    /// number of different HPO terms per MAxO term, largest first
    pub by_maxo: Vec<TermCount>,
    /// annotations per top-level organ system, largest first
    pub by_system: Vec<SystemCount>,
    /// element i = number of HPO terms that have i different MAxO terms
    pub maxo_per_hpo: Vec<usize>,
    /// HPO terms with three or more MAxO terms, largest first
    pub most_annotated_hpo: Vec<TermCount>,
    /// the MAxO hierarchy below diagnostic procedure, largest category first
    pub by_category: Vec<Category>,
}

fn sort_counts(counts: &mut [TermCount]) {
    counts.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.label.cmp(&b.label)));
}

pub fn analyze(
    annotations: &[MaxoAnnotation],
    hpo: &FullCsrOntology,
    maxo_ontology: &FullCsrOntology) -> Analysis {
    let mut maxo: HashMap<&str, (&str, HashSet<TermId>)> = HashMap::new();
    let mut per_term: BTreeMap<TermId, HashSet<&str>> = BTreeMap::new();
    let mut rows_per_term: HashMap<TermId, usize> = HashMap::new();
    let mut rows_per_maxo: Rows = HashMap::new();
    for annot in annotations {
        let id = annot.get_hpo_term_id();
        // resolve outdated (alternate) ids to the current one
        let id = hpo.primary_term_id(&id).cloned().unwrap_or(id);
        maxo.entry(annot.maxo_id())
            .or_insert_with(|| (annot.maxo_label(), HashSet::new()))
            .1
            .insert(id.clone());
        per_term.entry(id.clone()).or_default().insert(annot.maxo_id());
        *rows_per_term.entry(id.clone()).or_default() += 1;
        if let Ok(maxo_id) = annot.maxo_id().parse::<TermId>() {
            let maxo_id = maxo_ontology.primary_term_id(&maxo_id).cloned().unwrap_or(maxo_id);
            rows_per_maxo.entry(maxo_id).or_default().push(id);
        }
    }

    let mut by_maxo: Vec<TermCount> = maxo
        .into_iter()
        .map(|(id, (label, terms))| TermCount { id: id.to_string(), label: label.to_string(), count: terms.len() })
        .collect();
    sort_counts(&mut by_maxo);

    // a term with several parents counts towards each of its organ systems
    let mut by_system = Vec::new();
    for system in hpo.iter_child_ids(&PHENOTYPIC_ABNORMALITY) {
        let Some(term) = hpo.term_by_id(system) else { continue };
        let mut members: HashSet<&TermId> = hpo.iter_descendant_ids(system).collect();
        members.insert(system);
        by_system.push(SystemCount {
            id: system.to_string(),
            label: term.name().to_string(),
            annotations: members.iter().filter_map(|t| rows_per_term.get(*t)).sum(),
            annotated_terms: members.iter().filter(|t| rows_per_term.contains_key(**t)).count(),
            total_terms: members.len(),
        });
    }
    by_system.sort_by(|a, b| b.annotations.cmp(&a.annotations).then_with(|| a.label.cmp(&b.label)));

    let mut maxo_per_hpo = vec![0; 1];
    for term in hpo.iter_descendant_ids(&PHENOTYPIC_ABNORMALITY) {
        if !per_term.contains_key(term) {
            maxo_per_hpo[0] += 1;
        }
    }
    let mut most_annotated_hpo = Vec::new();
    for (id, terms) in &per_term {
        let n = terms.len();
        if maxo_per_hpo.len() <= n {
            maxo_per_hpo.resize(n + 1, 0);
        }
        maxo_per_hpo[n] += 1;
        if n >= 3 {
            let label = hpo.term_by_id(id).map(|t| t.name().to_string()).unwrap_or_default();
            most_annotated_hpo.push(TermCount { id: id.to_string(), label, count: n });
        }
    }
    sort_counts(&mut most_annotated_hpo);
        // MAXO:0000003 is "diagnostic procedure"
    let by_category = match "MAXO:0000003".parse::<TermId>() {
        Ok(root) => category(
            &root,
            &|t| maxo_ontology.iter_child_ids(t).cloned().collect(),
            &|t| maxo_ontology.term_by_id(t).map(|m| m.name().to_string()).unwrap_or_else(|| t.to_string()),
            &rows_per_maxo,
        )
        .map(|(node, _)| node.children)
        .unwrap_or_default(),
        Err(_) => Vec::new(),
    };
    Analysis {
        n_annotations: annotations.len(),
        n_hpo_terms: per_term.len(),
        by_maxo,
        by_system,
        maxo_per_hpo,
        most_annotated_hpo,
        by_category
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: u32) -> TermId {
        format!("MAXO:{n:07}").parse().unwrap()
    }

    #[test]
    fn a_category_counts_each_hpo_term_once_and_shows_direct_use() {
        // 1 has the children 2 and 3; only 1 and 2 are annotated
        let children = |t: &TermId| if *t == id(1) { vec![id(2), id(3)] } else { vec![] };
        let hpo: TermId = "HP:0000001".parse().unwrap();
        let rows: Rows = HashMap::from([(id(1), vec![hpo.clone()]), (id(2), vec![hpo.clone(), hpo])]);

        let (node, _) = category(&id(1), &children, &|t| t.to_string(), &rows).unwrap();

        assert_eq!((node.annotations, node.hpo_terms, node.maxo_terms), (3, 1, 2));
        let labels: Vec<&str> = node.children.iter().map(|c| c.label.as_str()).collect();
        assert_eq!(labels, vec!["MAXO:0000002", "(used directly)"]);
    }

    #[test]
    fn a_term_without_annotations_is_left_out() {
        assert!(category(&id(1), &|_| vec![], &|t| t.to_string(), &HashMap::new()).is_none());
    }
}