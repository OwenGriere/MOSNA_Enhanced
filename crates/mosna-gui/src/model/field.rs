//! One editable configuration key — port of `ParametersPanel._get_widget` and
//! `ParametersPanel.parse_value`.

use serde_yaml::Value;

/// Keys that pick a single column of the selected nodes file.
pub const COLUMN_KEYS: &[&str] = &[
    "X coordinates column",
    "Y coordinates column",
    "Phenotype column",
    "X coordinates column for niches",
    "Y coordinates column for niches",
];

/// Keys that pick one or several columns.
pub const MULTI_COLUMN_KEYS: &[&str] = &["Column to aggregate"];

/// Keys the Browser panel owns; they never appear in the Parameters panel.
pub const BROWSER_KEYS: &[&str] = &[
    "Nodes directory",
    "Network directory",
    "Patient column name",
    "Sample column name",
    "Extension",
];

/// The placeholder shown by a picker with nothing chosen.
pub const NO_SELECTION: &str = "— select column —";

/// Fixed option lists, as hard-coded in `ParametersPanel.FIXED_OPTIONS`.
pub fn fixed_options(key: &str) -> Option<&'static [&'static str]> {
    Some(match key {
        "Niches method" => &["NAS", "SCAN-IT"],
        "Processing method" => &["Aggregated nodes", "Per sample"],
        // `none` clusters the aggregated features directly. It is second so
        // that a sub-section without the key still defaults to umap.
        //
        // Both lists come from `mosna-config` rather than being written out
        // again here: the drop-down used to offer `hdbscan`, which the
        // validation refuses, and `ecg`, which the validation accepted and the
        // pipeline then rejected after the aggregation and the reduction had
        // already run.
        "reducer_type" => mosna_config::model::niche_params::IMPLEMENTED_REDUCERS,
        "clusterer_type" => mosna_config::model::niche_params::IMPLEMENTED_CLUSTERERS,
        "order" => &["1", "2"],
        "metric" => &["manhattan", "euclidean", "cosine"],
        "umap_mode" => mosna_config::model::niche_params::IMPLEMENTED_UMAP_MODES,
        "Edges method" => &["delaunay", "knn"],
        "stat_funcs" => &["np.mean,np.std", "np.mean"],
        "normalize" => &["total", "niche", "obs", "clr", "niche&obs", "all"],
        _ => return None,
    })
}

/// Explanations shown when hovering a parameter, from
/// `ParametersPanel.PARAM_TOOLTIPS`.
pub fn tooltip(key: &str) -> Option<&'static str> {
    Some(match key {
        "order" => "Neighbourhood depth: 1 = direct neighbours, 2 = also theirs.",
        "stat_funcs" => "Statistics taken over each neighbourhood: mean, or mean and std.",
        "stat_names" => "Column suffixes, set from stat_funcs.",
        "clusterer_type" => "Algorithm that calls the niches: leiden, gmm or spectral.",
        "metric" => "Distance used by UMAP. Unused without a reduction.",
        "normalize" => "Rescaling of the niche composition in the figures. all: one per variant.",
        "reducer_type" => "umap: project before clustering. none: cluster the NAS features as they are.",
        "select_nb_of_most_variable_features" => "Seurat: keep the N most variable NAS features (vst) before ScaleData.\nEmpty: all. Capped at columns × statistics.",
        "n_neighbors" => "UMAP neighbourhood size. Also caps k_cluster for leiden.",
        "min_dist" => "How tightly UMAP packs points. Smaller = tighter groups.",
        "umap_mode" => "umap-learn: Python's UMAP on the features.\nseurat: ScaleData, PCA, then uwot's UMAP.",
        "n_pcs" => "Seurat: principal components UMAP runs on (≤ 50).",
        "dim_clust" => "Dimensions of the projection the clusterer reads.",
        "k_cluster" => "Neighbours of the graph leiden partitions.",
        "n_clusters" => "Number of niches (gmm, spectral).",
        "resolution" => "Leiden granularity: lower = fewer niches.",
        "min_cluster_size" => "HDBSCAN minimum cluster size. Unused: no CPU implementation.",
        "Number of shuffle" => "Randomisations building the null distribution.",
        "Edges method" => "How isolated cells are reconnected: delaunay or knn.",
        "Min neighbors" => "Neighbours each cell keeps after trimming.",
        "Trim distance ratio" => "Cut edges longer than ratio × the cell's reference edge. Default 2.",
        "Trim number of edges" => "Which shortest edge is the reference (n-th). Default 3.",
        "Trim min distance" => "Edges shorter than this are never cut. Default 0.",
        "Trim distance" => "Cut every edge at or above this length. Empty: none.",
        "CPU" => "Cores used for parallel processing.",
        _ => return None,
    })
}

/// The last option of the `CPU` drop-down.
pub const THREADS_MAX: &str = "max";

/// The hover text of the Reduction box's `CPU`, which says more than the
/// other sections' `CPU` does.
const REDUCTION_CPU_TOOLTIP: &str = "Threads of the reduction (default: every core).\nmax: in seurat mode, also a parallel descent, not reproducible.";

/// The hover text of the Tysserand `CPU`, the same drop-down as the
/// Reduction box's.
pub const TYSSERAND_CPU_TOOLTIP: &str = "Samples built at once (default and max: every core).";

/// The kind of editor a key gets.
#[derive(Debug, Clone, PartialEq)]
pub enum FieldKind {
    /// A free-text box.
    Text { text: String },
    /// A drop-down over a fixed list.
    Choice {
        options: Vec<String>,
        selected: usize,
    },
    /// A drop-down over the columns of the selected nodes file.
    ColumnPicker {
        columns: Vec<String>,
        /// `None` means nothing is selected.
        selected: Option<String>,
    },
    /// A menu allowing several columns at once.
    MultiColumnPicker {
        columns: Vec<String>,
        selected: Vec<String>,
    },
    /// `index` or a chosen column.
    IndexPicker {
        columns: Vec<String>,
        /// `None` means the positional index.
        custom: Option<String>,
    },
    /// A path with a browse button.
    DirectoryPath { path: String },
}

/// One key of the configuration, with its editor state.
#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    pub key: String,
    pub kind: FieldKind,
    pub tooltip: Option<&'static str>,
    /// Cleared when the chosen algorithm makes the parameter irrelevant.
    pub enabled: bool,
}

impl Field {
    /// Choose the editor for `key`, seeded from its current `value`.
    ///
    /// The branch order matters and is the Python's: a key in
    /// `MULTI_COLUMN_FIELDS` wins over `COLUMN_FIELDS`, which wins over the
    /// boolean check, which wins over `FIXED_OPTIONS`.
    pub fn for_key(key: &str, value: &Value) -> Self {
        let kind = if MULTI_COLUMN_KEYS.contains(&key) {
            FieldKind::MultiColumnPicker {
                columns: Vec::new(),
                selected: selected_columns(value),
            }
        } else if COLUMN_KEYS.contains(&key) {
            FieldKind::ColumnPicker {
                columns: Vec::new(),
                selected: value.as_str().map(str::to_string),
            }
        } else if let Value::Bool(state) = value {
            FieldKind::Choice {
                options: vec!["True".into(), "False".into()],
                selected: usize::from(!*state),
            }
        } else if let Some(options) = fixed_options(key) {
            let options: Vec<String> = options.iter().map(|o| o.to_string()).collect();
            let selected = value
                .as_str()
                .and_then(|current| options.iter().position(|o| o == current))
                .unwrap_or(0);
            FieldKind::Choice { options, selected }
        } else if key == "Index" {
            FieldKind::IndexPicker {
                columns: Vec::new(),
                // `index` is the sentinel for "use the positional index".
                custom: value.as_str().filter(|v| *v != "index").map(str::to_string),
            }
        } else {
            FieldKind::Text {
                text: render(value),
            }
        };

        Self {
            key: key.to_string(),
            kind,
            tooltip: tooltip(key),
            enabled: true,
        }
    }

    /// A drop-down of thread counts, `1` to `cores`, then `max`, on `value`.
    ///
    /// A number is clamped into that range, so a configuration written on a
    /// larger machine opens on every core of this one rather than on an
    /// option that is not there; nothing at all opens on `cores` too, the
    /// default. `max` is its own option, not a synonym for `cores`: it also
    /// makes the Seurat mode's gradient descent parallel.
    pub fn thread_count(key: &str, value: &Value, cores: usize) -> Self {
        let cores = cores.max(1);
        let is_max = value
            .as_str()
            .is_some_and(|t| t.trim().eq_ignore_ascii_case(THREADS_MAX));
        let selected = if is_max {
            cores
        } else {
            value
                .as_i64()
                .map_or(cores, |n| (n.max(1) as usize).min(cores))
                - 1
        };
        let mut options: Vec<String> = (1..=cores).map(|n| n.to_string()).collect();
        options.push(THREADS_MAX.to_string());
        Self {
            key: key.to_string(),
            kind: FieldKind::Choice { options, selected },
            tooltip: Some(REDUCTION_CPU_TOOLTIP),
            enabled: true,
        }
    }

    /// The value to write back into the configuration.
    ///
    /// Port of `parse_value`, including the order of the coercions: `order` is
    /// exempt, then null-like text, then booleans, then integers, then floats,
    /// then bracketed literals, then plain text.
    pub fn value(&self) -> Value {
        match &self.kind {
            FieldKind::Text { text } => parse_text(&self.key, text),
            FieldKind::Choice { options, selected } => {
                parse_text(&self.key, options.get(*selected).map_or("", String::as_str))
            }
            FieldKind::ColumnPicker { selected, .. } => match selected {
                Some(column) if !column.is_empty() && !column.starts_with('—') => {
                    Value::String(column.clone())
                }
                _ => Value::Null,
            },
            FieldKind::MultiColumnPicker { selected, .. } => match selected.len() {
                0 => Value::Null,
                // A single column collapses to a scalar, which is what makes
                // `make_onehot` fire on the pipeline side.
                1 => Value::String(selected[0].clone()),
                _ => Value::Sequence(selected.iter().cloned().map(Value::String).collect()),
            },
            FieldKind::IndexPicker { custom, .. } => match custom {
                Some(column) if !column.is_empty() && !column.starts_with('—') => {
                    Value::String(column.clone())
                }
                _ => Value::String("index".into()),
            },
            FieldKind::DirectoryPath { path } => {
                if path.is_empty() {
                    Value::Null
                } else {
                    Value::String(path.clone())
                }
            }
        }
    }

    /// Replace the text of a text or choice field.
    pub fn set_text(&mut self, text: &str) {
        match &mut self.kind {
            FieldKind::Text { text: current } => *current = text.to_string(),
            FieldKind::Choice { options, selected } => {
                if let Some(position) = options.iter().position(|o| o == text) {
                    *selected = position;
                }
            }
            FieldKind::DirectoryPath { path } => *path = text.to_string(),
            FieldKind::ColumnPicker { selected, .. } => {
                *selected = Some(text.to_string());
            }
            FieldKind::IndexPicker { custom, .. } => {
                *custom = Some(text.to_string());
            }
            FieldKind::MultiColumnPicker { selected, .. } => {
                *selected = vec![text.to_string()];
            }
        }
    }

    /// Offer a new column list, keeping the current choice when it survives.
    pub fn set_available_columns(&mut self, available: &[String]) {
        match &mut self.kind {
            FieldKind::ColumnPicker { columns, selected } => {
                *columns = available.to_vec();
                if let Some(current) = selected {
                    if !available.contains(current) {
                        *selected = None;
                    }
                }
            }
            FieldKind::MultiColumnPicker { columns, selected } => {
                *columns = available.to_vec();
                selected.retain(|column| available.contains(column));
            }
            FieldKind::IndexPicker { columns, custom } => {
                *columns = available.to_vec();
                if let Some(current) = custom {
                    if !available.contains(current) {
                        *custom = None;
                    }
                }
            }
            _ => {}
        }
    }

    /// Set the chosen columns of a multi-column picker.
    pub fn set_selected_columns(&mut self, chosen: &[String]) {
        if let FieldKind::MultiColumnPicker { selected, .. } = &mut self.kind {
            *selected = chosen.to_vec();
        }
    }

    /// Choose a column for the index picker.
    pub fn set_custom_index(&mut self, column: &str) {
        if let FieldKind::IndexPicker { custom, .. } = &mut self.kind {
            *custom = Some(column.to_string());
        }
    }

    /// The currently chosen option of a choice field.
    pub fn choice(&self) -> Option<&str> {
        match &self.kind {
            FieldKind::Choice { options, selected } => options.get(*selected).map(String::as_str),
            _ => None,
        }
    }
}

/// The columns a `Column to aggregate` value names.
fn selected_columns(value: &Value) -> Vec<String> {
    match value {
        Value::String(one) => vec![one.clone()],
        Value::Sequence(items) => items
            .iter()
            .filter_map(|item| item.as_str().map(str::to_string))
            .collect(),
        _ => Vec::new(),
    }
}

/// Render a value for a text box.
fn render(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::Bool(state) => state.to_string(),
        Value::Number(number) => number.to_string(),
        Value::String(text) => text.clone(),
        Value::Sequence(items) => {
            let rendered: Vec<String> = items.iter().map(render).collect();
            format!("[{}]", rendered.join(", "))
        }
        other => serde_yaml::to_string(other)
            .unwrap_or_default()
            .trim()
            .to_string(),
    }
}

/// Port of the coercion ladder at the end of `parse_value`.
fn parse_text(key: &str, raw: &str) -> Value {
    let text = raw.trim();

    // Two keys whose valid values collide with the ladder below, and which
    // `assert_params` requires to be strings.
    //
    // `order` is `'1'`, which would become the integer 1. `reducer_type` is
    // `none`, the literal name of "no reduction", which the null rule would
    // turn into YAML's null — the panel would offer a choice and then write a
    // document its own validator rejects. Both are values the interface itself
    // puts in the box, so neither can be left to the coercion.
    if matches!(key, "order" | "reducer_type") {
        return Value::String(text.to_string());
    }

    let lowered = text.to_ascii_lowercase();
    if matches!(lowered.as_str(), "" | "none" | "null") {
        return Value::Null;
    }
    if lowered == "true" {
        return Value::Bool(true);
    }
    if lowered == "false" {
        return Value::Bool(false);
    }
    if let Ok(integer) = text.parse::<i64>() {
        return Value::Number(integer.into());
    }
    if let Ok(float) = text.parse::<f64>() {
        return Value::Number(serde_yaml::Number::from(float));
    }
    if text.starts_with('[') || text.starts_with('{') || text.starts_with('(') {
        // `ast.literal_eval` on the Python side; YAML parses the same flow
        // sequences and mappings.
        if let Ok(parsed) = serde_yaml::from_str::<Value>(text) {
            if matches!(parsed, Value::Sequence(_) | Value::Mapping(_)) {
                return parsed;
            }
        }
    }
    Value::String(text.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thread_count_is_offered_up_to_the_cores_and_written_as_an_integer() {
        let field = Field::thread_count("CPU", &Value::from(3), 8);
        let FieldKind::Choice { options, .. } = &field.kind else {
            panic!("not a choice")
        };
        assert_eq!(options.len(), 9);
        assert_eq!(options.last().map(String::as_str), Some("max"));
        assert_eq!(field.value(), Value::from(3));
        // `max` stays `max`, a string the validation accepts.
        assert_eq!(
            Field::thread_count("CPU", &Value::from("max"), 4).value(),
            Value::from("max")
        );
        // More than the machine has: every core of this one.
        assert_eq!(
            Field::thread_count("CPU", &Value::from(64), 8).value(),
            Value::from(8)
        );
        assert_eq!(
            Field::thread_count("CPU", &Value::Null, 4).value(),
            Value::from(4)
        );
    }

    #[test]
    fn a_boolean_starts_on_its_current_state() {
        let yes = Field::for_key("Plot Network", &Value::Bool(true));
        assert_eq!(yes.choice(), Some("True"));
        let no = Field::for_key("Plot Network", &Value::Bool(false));
        assert_eq!(no.choice(), Some("False"));
    }

    /// The reduction can be turned off from the panel, not only by hand in the
    /// configuration file.
    #[test]
    fn the_reducer_can_be_set_to_none() {
        let options = fixed_options("reducer_type").unwrap();
        assert!(options.contains(&"none"), "{options:?}");
        assert_eq!(options[0], "umap", "the default must stay first");

        let field = Field::for_key("reducer_type", &Value::String("none".into()));
        assert_eq!(field.choice(), Some("none"));
        assert_eq!(field.value(), Value::String("none".into()));
    }

    #[test]
    fn a_choice_starts_on_its_configured_option() {
        let field = Field::for_key("metric", &Value::String("cosine".into()));
        assert_eq!(field.choice(), Some("cosine"));
    }

    #[test]
    fn an_unknown_option_falls_back_to_the_first() {
        let field = Field::for_key("metric", &Value::String("mahalanobis".into()));
        assert_eq!(field.choice(), Some("manhattan"));
    }

    #[test]
    fn a_boolean_choice_reads_back_as_a_boolean() {
        let mut field = Field::for_key("Plot Network", &Value::Bool(true));
        assert_eq!(field.value(), Value::Bool(true));
        field.set_text("False");
        assert_eq!(field.value(), Value::Bool(false));
    }

    #[test]
    fn a_column_choice_that_disappears_is_cleared() {
        let mut field = Field::for_key("Phenotype column", &Value::String("Cluster".into()));
        field.set_available_columns(&["Type".into()]);
        assert_eq!(field.value(), Value::Null);
    }

    #[test]
    fn a_multi_column_choice_drops_columns_that_disappear() {
        let mut field = Field::for_key(
            "Column to aggregate",
            &Value::Sequence(vec![Value::String("A".into()), Value::String("B".into())]),
        );
        field.set_available_columns(&["A".into()]);
        assert_eq!(field.value(), Value::String("A".into()));
    }

    #[test]
    fn a_float_keeps_its_type() {
        let mut field = Field::for_key("min_dist", &Value::Null);
        field.set_text("0.0");
        assert!(field.value().as_f64().is_some());
        assert!(!field.value().is_i64(), "0.0 must not become the integer 0");
    }

    #[test]
    fn text_that_is_not_a_number_stays_text() {
        let mut field = Field::for_key("Some free-text key", &Value::Null);
        field.set_text("niche_cluster");
        assert_eq!(field.value(), Value::String("niche_cluster".into()));
    }

    #[test]
    fn a_sequence_renders_in_flow_style() {
        let field = Field::for_key(
            "stat_names",
            &Value::Sequence(vec![
                Value::String("mean".into()),
                Value::String("std".into()),
            ]),
        );
        match &field.kind {
            FieldKind::Text { text } => assert_eq!(text, "[mean, std]"),
            other => panic!("expected text, got {other:?}"),
        }
    }

    #[test]
    fn every_browser_key_is_recognised() {
        assert_eq!(BROWSER_KEYS.len(), 5);
        assert!(BROWSER_KEYS.contains(&"Extension"));
    }
}
