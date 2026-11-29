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
        "order" => "Neighborhood order for NAS aggregation.\n1 = direct neighbors only, 2 = includes 2nd-degree neighbors.",
        "stat_funcs" => "Statistics taken over each neighbourhood.\nnp.mean alone, or np.mean,np.std — this is what decides how many are computed.",
        "stat_names" => "Column suffixes for the statistics chosen in stat_funcs.\nRenaming them changes the column names, not what is computed.",
        "clusterer_type" => "Clustering algorithm used to define niches: leiden, gmm or spectral.",
        "metric" => "Distance metric the reducer compares observations with: euclidean, manhattan or cosine.\nUnused when reducer_type is none.",
        "normalize" => "Normalization applied to niche features before the model:\ntotal, niche, obs, clr, niche&obs, all.",
        "reducer_type" => "Dimensionality reduction applied before clustering.\numap: project the features first. none: cluster the aggregated features directly, which greys out the settings below.",
        "n_variable_features" => "How many of the aggregated columns to keep, ranked as Seurat's FindVariableFeatures (vst) ranks them over the whole cohort: the columns whose variance most exceeds what their mean predicts.\nEmpty: every column (the default). Seurat's own default is 2000.\nMeant for counts, like vst. Ignored when a single categorical column is aggregated (one-hot phenotypes).\nThe selection and its statistics are written under temp/intermediate_files/variable_features.",
        "n_neighbors" => "Number of neighbors used to build the local graph structure (UMAP / KNN).\nAlso caps k_cluster, so without a reduction it still applies to leiden (unused with gmm or spectral).",
        "min_dist" => "UMAP parameter: how tightly points can cluster in reduced space.\nSmaller = tighter groups. Unused when reducer_type is none.",
        "umap_mode" => "Which UMAP implementation is reproduced.\numap-learn (default): Python's umap-learn on the features themselves, spectral start.\nseurat: R Seurat — ScaleData, PCA, then RunUMAP with uwot (Annoy neighbours, ported in Rust as RAnnoy; spectral start) on the first n_pcs components.\nChoosing a mode fills n_neighbors, metric and min_dist with its own defaults (15 / euclidean / 0.1, or 30 / cosine / 0.3); they stay editable.\nUnused when reducer_type is none.",
        "n_pcs" => "Seurat mode: number of principal components UMAP is run on (RunUMAP dims = 1:n_pcs).\nAt most 50, and at most the number of features minus one.\nUnused in umap-learn mode and when reducer_type is none.",
        "dim_clust" => "Number of dimensions kept after reduction, used for clustering.\nUnused when reducer_type is none.",
        "k_cluster" => "Neighbors used during the clustering graph construction step.",
        "n_clusters" => "Number of clusters to produce (gmm, spectral).",
        "resolution" => "Leiden granularity. Lower → fewer clusters, higher → more clusters.",
        "min_cluster_size" => "HDBSCAN minimum cluster size. Below 1.0 it is a fraction of the cohort.\nUnused: HDBSCAN has no CPU implementation.",
        "Number of shuffle" => "Number of randomizations to build the null distribution for assortativity.",
        "Edges method" => "How cells left with too few neighbours are reconnected.\nThe network itself is always a Delaunay triangulation.\ndelaunay: shortest edges of the untrimmed triangulation, and shows the trimming settings.\nknn: nearest neighbours.",
        "Min neighbors" => "Minimum number of neighbours a cell must keep.\nCells below it after trimming are reconnected, by delaunay or knn.",
        "Trim distance ratio" => "Per-cell cut-off, as a multiple of the cell's reference edge.\nAn edge longer than ratio × reference edge is removed. Default 2.\nLower removes more edges; below 1 even the reference edge is cut.",
        "Trim number of edges" => "Which of the cell's shortest edges is its reference length (the n-th).\nA cell with no more edges than this is never trimmed. Default 3, at least 1.",
        "Trim min distance" => "Edges shorter than this are never removed, whatever the ratio.\nIn the unit of the coordinates (µm or pixels). Default 0: no floor.",
        "Trim distance" => "Global cut-off, applied after the per-cell trimming:\nevery edge at or above this length is removed, wherever it is.\nIn the unit of the coordinates (µm or pixels). Empty: no cut-off (default).",
        "CPU" => "Number of CPU cores for parallel processing.",
        _ => return None,
    })
}

/// The last option of the `CPU` drop-down.
pub const THREADS_MAX: &str = "max";

/// The hover text of the Reduction box's `CPU`, which says more than the
/// other sections' `CPU` does.
const REDUCTION_CPU_TOOLTIP: &str = "Threads the reduction runs on, up to the cores of this machine (the default), or max.\nA number: the embedding is the same whatever it is, only the time changes.\n  umap-learn: the neighbour search and the gradient descent are parallel.\n  seurat: ScaleData, PCA, RAnnoy and the fuzzy graph are parallel; uwot's gradient descent stays on one thread, its default.\nmax: every core, and in seurat mode uwot's gradient descent runs on them too (n_sgd_threads > 1) — faster, but the embedding then changes from run to run.\nThe run log says how many CPU were used.\nUnused when reducer_type is none.";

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
