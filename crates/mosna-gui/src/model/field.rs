//! One editable configuration key — port of `ParametersPanel._get_widget` and
//! `ParametersPanel.parse_value`.

use serde_yaml::Value;

use crate::docs::Text;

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

/// What hovering a parameter shows: its type, a one-line summary, and the
/// values it takes, in both languages. Drawn with the manual's colours.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hint {
    pub kind: &'static str,
    pub summary: Text,
    /// Each value, and what it does in a few words.
    pub options: &'static [(&'static str, Text)],
}

/// The hint of `key`, from `ParametersPanel.PARAM_TOOLTIPS` in its time.
pub fn tooltip(key: &str) -> Option<&'static Hint> {
    Some(match key {
        "order" => &Hint {
            kind: "string",
            summary: Text {
                en: "Depth of the neighbourhood.",
                fr: "Profondeur du voisinage.",
            },
            options: &[
                (
                    "1",
                    Text {
                        en: "direct neighbours",
                        fr: "voisins directs",
                    },
                ),
                (
                    "2",
                    Text {
                        en: "also their neighbours",
                        fr: "aussi leurs voisins",
                    },
                ),
            ],
        },
        "stat_funcs" => &Hint {
            kind: "string",
            summary: Text {
                en: "Statistics taken over each neighbourhood.",
                fr: "Statistiques prises sur chaque voisinage.",
            },
            options: &[
                (
                    "np.mean,np.std",
                    Text {
                        en: "two features per column",
                        fr: "deux caractéristiques par colonne",
                    },
                ),
                (
                    "np.mean",
                    Text {
                        en: "one feature per column",
                        fr: "une caractéristique par colonne",
                    },
                ),
            ],
        },
        "stat_names" => &Hint {
            kind: "list",
            summary: Text {
                en: "Column suffixes, set from stat_funcs.",
                fr: "Suffixes des colonnes, déduits de stat_funcs.",
            },
            options: &[],
        },
        "clusterer_type" => &Hint {
            kind: "string",
            summary: Text {
                en: "Algorithm that calls the niches.",
                fr: "Algorithme qui détermine les niches.",
            },
            options: &[
                (
                    "leiden",
                    Text {
                        en: "graph communities, set by resolution",
                        fr: "communautés d'un graphe, réglées par resolution",
                    },
                ),
                (
                    "gmm",
                    Text {
                        en: "Gaussian mixture of n_clusters",
                        fr: "mélange gaussien de n_clusters",
                    },
                ),
                (
                    "spectral",
                    Text {
                        en: "spectral clustering into n_clusters",
                        fr: "regroupement spectral en n_clusters",
                    },
                ),
            ],
        },
        "metric" => &Hint {
            kind: "string",
            summary: Text {
                en: "Distance UMAP compares cells with.",
                fr: "Distance avec laquelle UMAP compare les cellules.",
            },
            options: &[
                (
                    "euclidean",
                    Text {
                        en: "straight-line distance",
                        fr: "distance en ligne droite",
                    },
                ),
                (
                    "manhattan",
                    Text {
                        en: "sum of the differences",
                        fr: "somme des écarts",
                    },
                ),
                (
                    "cosine",
                    Text {
                        en: "angle between profiles",
                        fr: "angle entre les profils",
                    },
                ),
            ],
        },
        "normalize" => &Hint {
            kind: "string",
            summary: Text {
                en: "Rescaling of the niche composition in the figures.",
                fr: "Remise à l'échelle de la composition des niches dans les figures.",
            },
            options: &[(
                "all",
                Text {
                    en: "one figure per variant",
                    fr: "une figure par variante",
                },
            )],
        },
        "reducer_type" => &Hint {
            kind: "string",
            summary: Text {
                en: "Reduction before clustering.",
                fr: "Réduction avant le regroupement.",
            },
            options: &[
                (
                    "umap",
                    Text {
                        en: "project, then cluster the projection",
                        fr: "projeter, puis regrouper la projection",
                    },
                ),
                (
                    "none",
                    Text {
                        en: "cluster the NAS features as they are",
                        fr: "regrouper les caractéristiques NAS telles quelles",
                    },
                ),
            ],
        },
        "select_nb_of_most_variable_features" => &Hint {
            kind: "int or empty",
            summary: Text {
                en: "Seurat: the most variable NAS features kept before ScaleData.",
                fr: "Seurat : les caractéristiques NAS les plus variables gardées avant ScaleData.",
            },
            options: &[
                (
                    "empty",
                    Text {
                        en: "every feature (default)",
                        fr: "toutes les caractéristiques (défaut)",
                    },
                ),
                (
                    "N",
                    Text {
                        en: "the top N by vst, at most columns × statistics",
                        fr: "les N premières par vst, au plus colonnes × statistiques",
                    },
                ),
            ],
        },
        "n_neighbors" => &Hint {
            kind: "int",
            summary: Text {
                en: "UMAP neighbourhood size. Also caps k_cluster.",
                fr: "Taille du voisinage d'UMAP. Plafonne aussi k_cluster.",
            },
            options: &[],
        },
        "min_dist" => &Hint {
            kind: "float",
            summary: Text {
                en: "How tightly UMAP packs points: smaller = tighter.",
                fr: "À quel point UMAP tasse les points : plus petit = plus serré.",
            },
            options: &[],
        },
        "umap_mode" => &Hint {
            kind: "string",
            summary: Text {
                en: "Which UMAP is reproduced.",
                fr: "Quelle UMAP est reproduite.",
            },
            options: &[
                (
                    "umap-learn",
                    Text {
                        en: "Python's UMAP on the features (default)",
                        fr: "l'UMAP de Python sur les caractéristiques (défaut)",
                    },
                ),
                (
                    "seurat",
                    Text {
                        en: "ScaleData, PCA, then uwot's UMAP",
                        fr: "ScaleData, ACP, puis l'UMAP d'uwot",
                    },
                ),
            ],
        },
        "n_pcs" => &Hint {
            kind: "int",
            summary: Text {
                en: "Seurat: principal components UMAP runs on (≤ 50).",
                fr: "Seurat : composantes principales sur lesquelles tourne UMAP (≤ 50).",
            },
            options: &[],
        },
        "dim_clust" => &Hint {
            kind: "int",
            summary: Text {
                en: "Dimensions of the projection the clusterer reads.",
                fr: "Dimensions de la projection que lit le regroupement.",
            },
            options: &[],
        },
        "k_cluster" => &Hint {
            kind: "int",
            summary: Text {
                en: "Neighbours of the graph leiden partitions.",
                fr: "Voisins du graphe que partitionne leiden.",
            },
            options: &[],
        },
        "n_clusters" => &Hint {
            kind: "int",
            summary: Text {
                en: "Number of niches (gmm, spectral).",
                fr: "Nombre de niches (gmm, spectral).",
            },
            options: &[],
        },
        "resolution" => &Hint {
            kind: "float",
            summary: Text {
                en: "Leiden granularity: lower = fewer niches.",
                fr: "Granularité de Leiden : plus bas = moins de niches.",
            },
            options: &[],
        },
        "min_cluster_size" => &Hint {
            kind: "int",
            summary: Text {
                en: "HDBSCAN minimum size. Unused: no CPU implementation.",
                fr: "Taille minimale HDBSCAN. Inutilisé : pas d'implémentation CPU.",
            },
            options: &[],
        },
        "Number of shuffle" => &Hint {
            kind: "int",
            summary: Text {
                en: "Randomisations building the null distribution.",
                fr: "Permutations construisant la distribution nulle.",
            },
            options: &[],
        },
        "Edges method" => &Hint {
            kind: "string",
            summary: Text {
                en: "How isolated cells are reconnected.",
                fr: "Comment les cellules isolées sont reconnectées.",
            },
            options: &[
                (
                    "delaunay",
                    Text {
                        en: "shortest untrimmed edges; shows the trimming",
                        fr: "arêtes non coupées les plus courtes ; affiche la coupe",
                    },
                ),
                (
                    "knn",
                    Text {
                        en: "nearest neighbours",
                        fr: "plus proches voisines",
                    },
                ),
            ],
        },
        "Min neighbors" => &Hint {
            kind: "int",
            summary: Text {
                en: "Neighbours each cell keeps after trimming.",
                fr: "Voisins que chaque cellule garde après la coupe.",
            },
            options: &[],
        },
        "Trim distance ratio" => &Hint {
            kind: "float",
            summary: Text {
                en: "Cut edges longer than ratio × the reference edge. Default 2.",
                fr: "Coupe les arêtes plus longues que ratio × l'arête de référence. Défaut 2.",
            },
            options: &[],
        },
        "Trim number of edges" => &Hint {
            kind: "int",
            summary: Text {
                en: "Which shortest edge is the reference (n-th). Default 3.",
                fr: "Quelle arête la plus courte sert de référence (la n-ième). Défaut 3.",
            },
            options: &[],
        },
        "Trim min distance" => &Hint {
            kind: "float",
            summary: Text {
                en: "Edges shorter than this are never cut. Default 0.",
                fr: "Les arêtes plus courtes ne sont jamais coupées. Défaut 0.",
            },
            options: &[],
        },
        "Trim distance" => &Hint {
            kind: "float or empty",
            summary: Text {
                en: "Cut every edge at or above this length. Empty: none.",
                fr: "Coupe toute arête de cette longueur ou plus. Vide : aucune.",
            },
            options: &[],
        },
        "CPU" => &Hint {
            kind: "int",
            summary: Text {
                en: "Cores used for parallel processing.",
                fr: "Coeurs utilisés pour le calcul parallèle.",
            },
            options: &[],
        },
        _ => return None,
    })
}

/// The last option of the `CPU` drop-down.
pub const THREADS_MAX: &str = "max";

/// The hint of the Reduction box's `CPU`.
const REDUCTION_CPU_TOOLTIP: Hint = Hint {
    kind: "int or max",
    summary: Text {
        en: "Threads of the reduction.",
        fr: "Threads de la réduction.",
    },
    options: &[
        (
            "1 … cores",
            Text {
                en: "same embedding, only the time changes (default: all)",
                fr: "même plongement, seul le temps change (défaut : tous)",
            },
        ),
        (
            "max",
            Text {
                en: "seurat: parallel descent too, not reproducible",
                fr: "seurat : descente parallèle aussi, non reproductible",
            },
        ),
    ],
};

/// The hint of the Tysserand `CPU`, the same drop-down as the Reduction box's.
pub const TYSSERAND_CPU_TOOLTIP: Hint = Hint {
    kind: "int or max",
    summary: Text {
        en: "Samples built at the same time.",
        fr: "Échantillons construits en même temps.",
    },
    options: &[
        (
            "1 … cores",
            Text {
                en: "that many, capped by the samples",
                fr: "autant, plafonné par les échantillons",
            },
        ),
        (
            "max",
            Text {
                en: "every core (default)",
                fr: "tous les coeurs (défaut)",
            },
        ),
    ],
};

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
    pub tooltip: Option<&'static Hint>,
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
            tooltip: Some(&REDUCTION_CPU_TOOLTIP),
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

    /// Every hint speaks both languages, its values included.
    #[test]
    fn every_hint_is_translated() {
        let keys = [
            "order",
            "stat_funcs",
            "stat_names",
            "clusterer_type",
            "metric",
            "normalize",
            "reducer_type",
            "select_nb_of_most_variable_features",
            "n_neighbors",
            "min_dist",
            "umap_mode",
            "n_pcs",
            "dim_clust",
            "k_cluster",
            "n_clusters",
            "resolution",
            "min_cluster_size",
            "Number of shuffle",
            "Edges method",
            "Min neighbors",
            "Trim distance ratio",
            "Trim number of edges",
            "Trim min distance",
            "Trim distance",
            "CPU",
        ];
        let hints = keys
            .iter()
            .map(|key| tooltip(key).unwrap_or_else(|| panic!("`{key}` has no hint")))
            .chain([&REDUCTION_CPU_TOOLTIP, &TYSSERAND_CPU_TOOLTIP]);
        for hint in hints {
            let texts = std::iter::once(hint.summary).chain(hint.options.iter().map(|(_, t)| *t));
            for text in texts {
                assert!(!text.en.is_empty() && !text.fr.is_empty(), "{hint:?}");
                assert_ne!(text.en, text.fr, "{hint:?}");
            }
        }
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
