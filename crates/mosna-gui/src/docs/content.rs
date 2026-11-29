//! The manual's text, in English and French.
//!
//! Adapted from the Python interface's HTML manual, with an installation chapter the
//! Python version does not have — the Python was always run from a checkout,
//! this is installed.
//!
//! Keeping the text here rather than in a data file means the compiler checks
//! its structure, and the test suite can compare it against what the interface
//! actually offers.

use super::model::{
    Block, CalloutKind, Chapter, Citation as C, ParameterRow as Row, Section, Text as T,
};

/// Assemble every chapter.
pub fn chapters() -> Vec<Chapter> {
    vec![
        installation(),
        getting_started(),
        workflow(),
        parameters(),
        results(),
        credits(),
    ]
}

// ---------------------------------------------------------------------------
// Installation
// ---------------------------------------------------------------------------

fn installation() -> Chapter {
    Chapter {
        id: "installation",
        title: T::new("Installation", "Installation"),
        sections: vec![
            Section {
                id: "install-requirements",
                title: T::new("Requirements", "Prérequis"),
                blocks: vec![
                    Block::Paragraph(T::new(
                        "MOSNA is a native application: everything it computes, it computes \
                         itself — no conda environment, no scientific stack.",
                        "MOSNA est une application native : tout ce qu'elle calcule, elle le \
                         calcule elle-même — pas d'environnement conda, pas de pile \
                         scientifique.",
                    )),
                    Block::Paragraph(T::new(
                        "The figures are the one exception. They are drawn by xy, a Python \
                         charting library, which is what makes each of them both an image and \
                         a chart you can pan, zoom and read values off. So the machine needs \
                         Python 3.11 or newer — and nothing else from it: the installer builds \
                         a small environment of its own under the install directory and puts \
                         the renderer there, leaving whatever Python you work in untouched.",
                        "Les figures sont la seule exception. Elles sont dessinées par xy, une \
                         bibliothèque graphique Python, ce qui fait de chacune à la fois une \
                         image et un graphique que l'on peut déplacer, zoomer et dont on peut \
                         lire les valeurs. La machine a donc besoin de Python 3.11 ou plus \
                         récent — et de rien d'autre : l'installateur construit un petit \
                         environnement à lui sous le dossier d'installation et y place le \
                         moteur de rendu, sans toucher au Python dans lequel vous travaillez.",
                    )),
                    Block::Paragraph(T::new(
                        "Building it requires the Rust toolchain. Installing it requires \
                         nothing beyond your own user account — no administrator rights.",
                        "La construire demande la chaîne d'outils Rust. L'installer ne demande \
                         rien de plus que votre compte utilisateur — aucun droit administrateur.",
                    )),
                    Block::Code {
                        caption: T::new(
                            "Install the Rust toolchain, once",
                            "Installer la chaîne d'outils Rust, une seule fois",
                        ),
                        lines: vec![
                            "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh",
                        ],
                    },
                    Block::Code {
                        caption: T::new(
                            "And Python, if the machine has none",
                            "Et Python, si la machine n'en a pas",
                        ),
                        lines: vec![
                            "sudo apt install python3 python3-venv    # Debian, Ubuntu, Mint",
                            "sudo dnf install python3                 # Fedora, RHEL",
                            "sudo pacman -S python                    # Arch, Manjaro",
                            "winget install Python.Python.3.13        # Windows",
                        ],
                    },
                    Block::Callout {
                        kind: CalloutKind::Note,
                        text: T::new(
                            "Setting MOSNA_PYTHON points MOSNA at a particular interpreter, \
                             which is what to do when you already keep an environment with xy \
                             in it.",
                            "Définir MOSNA_PYTHON désigne un interpréteur particulier, ce qu'il \
                             faut faire si vous entretenez déjà un environnement contenant xy.",
                        ),
                    },
                    Block::Callout {
                        kind: CalloutKind::Note,
                        text: T::new(
                            "Open a new terminal after installing Rust, so that the new \
                             commands are on your PATH.",
                            "Ouvrez un nouveau terminal après avoir installé Rust, pour que \
                             les nouvelles commandes soient dans votre PATH.",
                        ),
                    },
                ],
            },
            Section {
                id: "install-linux",
                title: T::new("Installing on Linux", "Installer sous Linux"),
                blocks: vec![
                    Block::Paragraph(T::new(
                        "From the MOSNA_Rust directory, one command builds the application \
                         and installs it into your home. The first build takes a few minutes.",
                        "Depuis le dossier MOSNA_Rust, une seule commande construit \
                         l'application et l'installe dans votre dossier personnel. La première \
                         construction prend quelques minutes.",
                    )),
                    Block::Code {
                        caption: T::new("Install", "Installer"),
                        lines: vec!["cd MOSNA_Rust", "./install.sh"],
                    },
                    Block::Paragraph(T::new(
                        "This places the two programs in ~/.local/bin, adds MOSNA to your \
                         application menu, and puts a launcher on your desktop — a double \
                         click starts the interface.",
                        "Cela place les deux programmes dans ~/.local/bin, ajoute MOSNA à votre \
                         menu d'applications, et dépose un lanceur sur votre bureau — un double \
                         clic démarre l'interface.",
                    )),
                    Block::List(vec![
                        T::new(
                            "mosna-gui — the graphical interface",
                            "mosna-gui — l'interface graphique",
                        ),
                        T::new(
                            "mosna — the command line, for scripts and clusters",
                            "mosna — la ligne de commande, pour les scripts et les calculateurs",
                        ),
                    ]),
                    Block::Code {
                        caption: T::new("Other options", "Autres options"),
                        lines: vec![
                            "./install.sh --dry-run              # show what would happen",
                            "./install.sh --prefix /usr/local    # install for everyone",
                            "./install.sh --uninstall            # remove it again",
                        ],
                    },
                    Block::Callout {
                        kind: CalloutKind::Tip,
                        text: T::new(
                            "If your desktop asks whether to trust the launcher, allow it \
                             once. The installer already marks the file executable, which is \
                             what most desktops need.",
                            "Si votre bureau demande s'il faut faire confiance au lanceur, \
                             autorisez-le une fois. L'installeur marque déjà le fichier comme \
                             exécutable, ce qu'attendent la plupart des bureaux.",
                        ),
                    },
                ],
            },
            Section {
                id: "install-windows",
                title: T::new("Installing on Windows", "Installer sous Windows"),
                blocks: vec![
                    Block::Paragraph(T::new(
                        "Double-click INSTALLATION.exe in the MOSNA folder. A window asks \
                         where to put MOSNA, whether to add a desktop shortcut and whether to \
                         install the figures, then installs whatever is missing (the Microsoft \
                         C++ build tools, Rust, Python) and MOSNA itself.",
                        "Double-cliquez sur INSTALLATION.exe dans le dossier de MOSNA. Une \
                         fenêtre demande où placer MOSNA, s'il faut un raccourci sur le bureau \
                         et s'il faut installer les figures, puis installe ce qui manque (outils \
                         C++ de Microsoft, Rust, Python) et MOSNA lui-même.",
                    )),
                    Block::Paragraph(T::new(
                        "This installs into %LOCALAPPDATA%\\Programs\\MOSNA, with a shortcut in \
                         the Start Menu and, if asked for, one on your desktop.",
                        "Cela installe dans %LOCALAPPDATA%\\Programs\\MOSNA, avec un raccourci \
                         dans le menu Démarrer et, si vous l'avez demandé, un sur le bureau.",
                    )),
                    Block::Paragraph(T::new(
                        "To remove it again, double-click UNINSTALL.exe in the MOSNA folder. \
                         It removes MOSNA and its shortcuts and, if you tick them, the C++ \
                         build tools, Rust and Python that the installation added — and the \
                         MOSNA folder itself. Your configuration is kept.",
                        "Pour le désinstaller, double-cliquez sur UNINSTALL.exe dans le dossier \
                         de MOSNA. Il supprime MOSNA et ses raccourcis et, si vous les cochez, \
                         les outils C++, Rust et Python que l'installation a ajoutés — ainsi que \
                         le dossier de MOSNA lui-même. Votre configuration est conservée.",
                    )),
                    Block::Code {
                        caption: T::new(
                            "Or, MOSNA alone, from a terminal",
                            "Ou, MOSNA seul, depuis un terminal",
                        ),
                        lines: vec![
                            "cd MOSNA_Enhanced",
                            "target\\release\\mosna-install.exe --uninstall",
                        ],
                    },
                ],
            },
            Section {
                id: "install-after",
                title: T::new("After installing", "Après l'installation"),
                blocks: vec![
                    Block::Paragraph(T::new(
                        "Start MOSNA from the desktop icon, from your application menu, or \
                         from a terminal.",
                        "Démarrez MOSNA depuis l'icône du bureau, depuis votre menu \
                         d'applications, ou depuis un terminal.",
                    )),
                    Block::Code {
                        caption: T::new("From a terminal", "Depuis un terminal"),
                        lines: vec!["mosna-gui", "mosna --help"],
                    },
                    Block::Paragraph(T::new(
                        "Your settings are kept separately from the installed copy, so \
                         reinstalling or upgrading never overwrites them.",
                        "Vos réglages sont conservés séparément de la copie installée : \
                         réinstaller ou mettre à jour ne les écrase jamais.",
                    )),
                    Block::Callout {
                        kind: CalloutKind::Note,
                        text: T::new(
                            "If the commands are not found, ~/.local/bin is not on your PATH. \
                             The installer says so at the end and prints the full path you can \
                             use instead.",
                            "Si les commandes sont introuvables, ~/.local/bin n'est pas dans \
                             votre PATH. L'installeur le signale à la fin et affiche le chemin \
                             complet que vous pouvez utiliser à la place.",
                        ),
                    },
                ],
            },
        ],
    }
}

// ---------------------------------------------------------------------------
// Getting started
// ---------------------------------------------------------------------------

fn getting_started() -> Chapter {
    Chapter {
        id: "getting-started",
        title: T::new("Getting started", "Premiers pas"),
        sections: vec![
            Section {
                id: "purpose",
                title: T::new("What this interface is for", "À quoi sert cette interface"),
                blocks: vec![
                    Block::Paragraph(T::new(
                        "This interface analyses spatial omics data using networks. It drives \
                         Tysserand and MOSNA step by step, so you can run a whole spatial \
                         analysis without writing code.",
                        "Cette interface analyse des données omiques spatiales à l'aide de \
                         réseaux. Elle pilote Tysserand et MOSNA étape par étape, ce qui permet \
                         de mener une analyse spatiale complète sans écrire de code.",
                    )),
                    Block::List(vec![
                        T::new(
                            "Step 1 — Tysserand reconstructs a spatial network per sample.",
                            "Étape 1 — Tysserand reconstruit un réseau spatial par échantillon.",
                        ),
                        T::new(
                            "Step 2 — Assortativity measures which cell types sit next to which.",
                            "Étape 2 — L'assortativité mesure quels types cellulaires voisinent \
                             avec quels autres.",
                        ),
                        T::new(
                            "Step 3 — Niche Analysis groups neighbourhoods into spatial niches.",
                            "Étape 3 — L'analyse de niches regroupe les voisinages en niches \
                             spatiales.",
                        ),
                    ]),
                ],
            },
            Section {
                id: "working-directory",
                title: T::new(
                    "Start-up and working directory",
                    "Démarrage et répertoire de travail",
                ),
                blocks: vec![
                    Block::Paragraph(T::new(
                        "On launch you must choose a folder. Without a working directory the \
                         interface stays disabled.",
                        "Au démarrage, vous devez choisir un dossier. Sans répertoire de \
                         travail, l'interface reste désactivée.",
                    )),
                    Block::Paragraph(T::new(
                        "That folder is where everything is written: the results, and the \
                         intermediate network files under temp.",
                        "C'est dans ce dossier que tout est écrit : les résultats, et les \
                         fichiers réseau intermédiaires sous temp.",
                    )),
                    Block::Callout {
                        kind: CalloutKind::Tip,
                        text: T::new(
                            "Create a new folder at the moment you choose the working \
                             directory. That folder becomes your analysis.",
                            "Créez un nouveau dossier au moment de choisir le répertoire de \
                             travail. Ce dossier devient votre analyse.",
                        ),
                    },
                ],
            },
            Section {
                id: "input-files",
                title: T::new("Input files", "Fichiers d'entrée"),
                blocks: vec![
                    Block::Paragraph(T::new(
                        "You need at least one CSV or Parquet file listing cells with their \
                         coordinates and attributes. Tysserand turns those into nodes and \
                         edges.",
                        "Il vous faut au moins un fichier CSV ou Parquet listant les cellules \
                         avec leurs coordonnées et leurs attributs. Tysserand en tire des \
                         noeuds et des arêtes.",
                    )),
                    Block::Paragraph(T::new(
                        "If you have no coordinates but already have edges, you can skip \
                         straight to assortativity and niche analysis, provided the files \
                         follow the naming below.",
                        "Si vous n'avez pas de coordonnées mais déjà des arêtes, vous pouvez \
                         passer directement à l'assortativité et à l'analyse de niches, à \
                         condition que les fichiers respectent le nommage ci-dessous.",
                    )),
                    Block::Code {
                        caption: T::new("File naming", "Nommage des fichiers"),
                        lines: vec![
                            "# For Tysserand (step 1):",
                            "nodes_{patient-name}-{patient-id}_{sample-name}-{sample-id}.parquet",
                            "",
                            "# To start directly at step 2 or 3, two files per sample:",
                            "nodes_{patient-name}-{patient-id}_{sample-name}-{sample-id}.parquet",
                            "edges_{patient-name}-{patient-id}_{sample-name}-{sample-id}.parquet",
                        ],
                    },
                    Block::Paragraph(T::new(
                        "The second level is optional: for a dataset with patients only, \
                         leave the sample column name empty and name the files \
                         nodes_patient-01.parquet.",
                        "Le second niveau est facultatif : pour un jeu de données par patient \
                         seulement, laissez le nom de colonne d'échantillon vide et nommez les \
                         fichiers nodes_patient-01.parquet.",
                    )),
                    Block::Callout {
                        kind: CalloutKind::Warning,
                        text: T::new(
                            "If the patient or sample column name does not match what the file \
                             names actually contain, the table stays empty. That is the most \
                             common reason nothing appears.",
                            "Si le nom de colonne patient ou échantillon ne correspond pas à ce \
                             que contiennent réellement les noms de fichiers, la table reste \
                             vide. C'est la raison la plus fréquente pour laquelle rien \
                             n'apparaît.",
                        ),
                    },
                    Block::Paragraph(T::new(
                        "Press 'Refresh Nodes' to list your raw files, and 'Refresh Networks' \
                         to list reconstructed networks. Nothing is read before you do: \
                         choosing the working directory lists no file, and a network is only \
                         listed until you choose it in the Network tab.",
                        "Appuyez sur « Refresh Nodes » pour lister vos fichiers bruts, et sur \
                         « Refresh Networks » pour lister les réseaux reconstruits. Rien n'est \
                         lu avant : choisir le répertoire de travail ne liste aucun fichier, et \
                         un réseau n'est que listé tant que vous ne le choisissez pas dans \
                         l'onglet Network.",
                    )),
                ],
            },
        ],
    }
}

// ---------------------------------------------------------------------------
// How it works
// ---------------------------------------------------------------------------

fn workflow() -> Chapter {
    Chapter {
        id: "workflow",
        title: T::new("How it works", "Fonctionnement"),
        sections: vec![
            Section {
                id: "panels",
                title: T::new("The three panels", "Les trois panneaux"),
                blocks: vec![
                    Block::List(vec![
                        T::new(
                            "Browser, on the left — where your data is and how the files are \
                             named. Nothing is computed here; it prepares the paths.",
                            "Browser, à gauche — où sont vos données et comment les fichiers \
                             sont nommés. Rien n'y est calculé ; il prépare les chemins.",
                        ),
                        T::new(
                            "Viewer, in the middle — figures, the network drawn from the files \
                             themselves, the queue of analyses, the log of a running analysis, \
                             and this manual.",
                            "Viewer, au centre — les figures, le réseau tracé directement \
                             depuis les fichiers, la file d'attente des analyses, le journal de \
                             l'analyse en cours, et ce manuel.",
                        ),
                        T::new(
                            "Parameters, on the right — every setting, plus the buttons that \
                             run the three steps.",
                            "Parameters, à droite — tous les réglages, ainsi que les boutons qui \
                             lancent les trois étapes.",
                        ),
                    ]),
                    Block::Paragraph(T::new(
                        "Selecting a file in the Browser reads its column names, so the \
                         parameter drop-downs offer real columns instead of free text.",
                        "Sélectionner un fichier dans le Browser lit ses noms de colonnes : les \
                         listes déroulantes des paramètres proposent alors de vraies colonnes \
                         plutôt qu'un texte libre.",
                    )),
                    Block::Image {
                        asset: "images/GUI.png",
                        caption: T::new(
                            "The three panels of the interface",
                            "Les trois panneaux de l'interface",
                        ),
                    },
                    Block::Paragraph(T::new(
                        "Click the Browser's or the Parameters' title to fold that panel down \
                         to a band carrying its name; click the band to bring it back, at the \
                         width it had. The Viewer between them takes whatever they leave, \
                         which is how the Network tab gets a screen's width to draw in. The \
                         Viewer itself does not fold.",
                        "Cliquez sur le titre du Browser ou des Parameters pour replier ce \
                         panneau en une bande portant son nom ; cliquez sur la bande pour le \
                         rouvrir, à la largeur qu'il avait. Le Viewer entre les deux prend \
                         tout ce qu'ils laissent, ce qui donne à l'onglet Network la largeur \
                         d'un écran pour tracer. Le Viewer, lui, ne se replie pas.",
                    )),
                    Block::Paragraph(T::new(
                        "The Viewer's Network tab draws a sample from its nodes and edges \
                         files rather than from a figure. Choose the patient, then the sample; \
                         a dataset with no sample column asks only for the patient. Drag to \
                         pan, scroll or use the zoom buttons, and hover a cell to read the \
                         columns you ticked in the margin. Colouring by a column of labels — a \
                         phenotype, a niche — gives a legend of its values; colouring by a \
                         measured column gives a colour bar over its range, in a ramp you \
                         choose. Tick up to four columns and each cell is drawn in a blend of \
                         their ramps, weighted by how strongly that cell expresses each one — \
                         so a cell high in the red column and the blue one is neither red nor \
                         blue. A blend cannot be read back: the bars in the margin describe \
                         each column on its own, and the tooltip carries the values. A cell \
                         with no value in any of the chosen columns stays grey. Every cell \
                         and every edge is drawn at any zoom; a cell shrinks as you zoom out \
                         and grows back as you zoom in.",
                        "L'onglet Network du Viewer trace un échantillon depuis ses fichiers de \
                         nœuds et d'arêtes plutôt que depuis une figure. Choisissez le patient, \
                         puis l'échantillon ; un jeu de données sans colonne d'échantillon ne \
                         demande que le patient. Glisser pour se déplacer, molette ou boutons \
                         de zoom, survoler une cellule pour lire les colonnes cochées en \
                         marge. Colorer par une colonne d'étiquettes — un phénotype, une niche \
                         — donne une légende de ses valeurs ; colorer par une colonne mesurée \
                         donne une barre de couleur sur son étendue, dans une palette que \
                         vous choisissez. Cochez jusqu'à quatre colonnes et chaque cellule est \
                         tracée dans un mélange de leurs palettes, pondéré par la force avec \
                         laquelle elle exprime chacune — une cellule forte dans la colonne \
                         rouge et dans la bleue n'est ni rouge ni bleue. Un mélange ne se \
                         relit pas : les barres en marge décrivent chaque colonne seule, et \
                         l'infobulle porte les valeurs. Une cellule sans valeur dans aucune \
                         des colonnes choisies reste grise. Toutes les cellules et toutes les \
                         arêtes sont tracées à tout niveau de zoom ; une cellule rétrécit quand \
                         on dézoome et grossit quand on zoome.",
                    )),
                    Block::Paragraph(T::new(
                        "The analysis buttons never wait for each other. Pressed while an \
                         analysis runs, a button adds its analysis to the Viewer's Queue tab, \
                         with the settings the panels show at that moment; the analyses then \
                         run one after the other, in the order they were added. Each has its \
                         own progress bar, and the red cross beside it removes a waiting \
                         analysis from the queue or cancels the one running.",
                        "Les boutons d'analyse n'attendent jamais. Pressé pendant qu'une \
                         analyse tourne, un bouton ajoute son analyse à l'onglet Queue du \
                         Viewer, avec les réglages affichés à ce moment ; les analyses \
                         s'exécutent ensuite l'une après l'autre, dans l'ordre d'ajout. \
                         Chacune a sa barre de progression, et la croix rouge à côté retire \
                         une analyse en attente ou annule celle en cours.",
                    )),
                    Block::Paragraph(T::new(
                        "Under each analysis, the Queue also shows its computing time, stage \
                         by stage — Delaunay triangulation and reconnection for step 1, the \
                         assortativity and its permutations for step 2, aggregation, \
                         reduction and clustering for step 3. These are the algorithms alone: \
                         checking, reading and writing files and drawing figures are left \
                         out, so they are the numbers to compare in a benchmark. Where the \
                         samples run in parallel the time is summed over them, so on several \
                         cores it can exceed the duration shown beside the state. A stage \
                         marked cached was read from an earlier run instead of computed.",
                        "Sous chaque analyse, la Queue affiche aussi son temps de calcul, \
                         étape par étape : triangulation de Delaunay et reconnexion pour \
                         l'étape 1, assortativité et permutations pour l'étape 2, \
                         agrégation, réduction et regroupement pour l'étape 3. Ce sont les \
                         algorithmes seuls : la vérification, la lecture et l'écriture des \
                         fichiers et le tracé des figures en sont exclus, ce sont donc les \
                         valeurs à comparer dans un benchmark. Quand les échantillons \
                         tournent en parallèle, le temps est additionné sur eux : sur \
                         plusieurs coeurs, il peut dépasser la durée affichée à côté de \
                         l'état. Une étape marquée cached a été relue d'un run précédent au \
                         lieu d'être calculée.",
                    )),
                ],
            },
            Section {
                id: "sensitivity",
                title: T::new("Sensitivity analysis", "Analyse de sensibilité"),
                blocks: vec![
                    Block::Paragraph(T::new(
                        "A sensitivity analysis runs step 3 over a grid of parameters — \
                         resolution from 0.005 to 0.05, two neighbourhood orders, several \
                         clusterers — and compares what each combination finds. Every point \
                         of the grid is an ordinary niche analysis, written under \
                         Niche_Analysis/sensitivity_analysis.",
                        "Une analyse de sensibilité lance l'étape 3 sur une grille de \
                         paramètres (une résolution de 0,005 à 0,05, deux ordres de voisinage, \
                         plusieurs méthodes de regroupement) et compare ce que trouve chaque \
                         combinaison. Chaque point de la grille est une analyse de niches \
                         ordinaire, écrite sous Niche_Analysis/sensitivity_analysis.",
                    )),
                    Block::List(vec![
                        T::new(
                            "Start the sensitivity analysis runs the grid from the interface, \
                             one run after the other, and fills the table as it goes.",
                            "Start the sensitivity analysis lance la grille depuis \
                             l'interface, un run après l'autre, et remplit le tableau au fur et \
                             à mesure.",
                        ),
                        T::new(
                            "Write the plan (log) runs nothing. It writes \
                             sensitivity_plan.log, which explains everything the analysis \
                             will do: the cohort, the values of each parameter, every run in \
                             order with what it recomputes, how many aggregations and \
                             projections that costs, and where the results go. The \
                             explanation is also shown in the Log tab.",
                            "Write the plan (log) ne lance rien. Il écrit \
                             sensitivity_plan.log, qui explique tout ce que l'analyse va faire \
                             : la cohorte, les valeurs de chaque paramètre, chaque run dans \
                             l'ordre avec ce qu'il recalcule, combien d'agrégations et de \
                             projections cela coûte, et où vont les résultats. L'explication \
                             s'affiche aussi dans l'onglet Log.",
                        ),
                    ]),
                    Block::Paragraph(T::new(
                        "The same file runs the analysis from a terminal, with a progress bar \
                         for the grid and one for the run in progress. It holds the whole \
                         configuration the runs start from, so it runs what was reviewed even \
                         if configuration.yaml has changed since — and it can be copied to a \
                         cluster and run there.",
                        "Le même fichier lance l'analyse depuis un terminal, avec une barre de \
                         progression pour la grille et une pour le run en cours. Il contient \
                         toute la configuration dont partent les runs : il exécute donc ce \
                         qui a été relu, même si configuration.yaml a changé depuis, et il \
                         peut être copié sur un cluster et lancé là-bas.",
                    )),
                    Block::Code {
                        caption: T::new(
                            "Read the plan, run it, or run it in another directory:",
                            "Lire le plan, le lancer, ou le lancer dans un autre répertoire :",
                        ),
                        lines: vec![
                            "mosna sensitivity-analysis --log sensitivity_plan.log --plan-only",
                            "mosna sensitivity-analysis --log sensitivity_plan.log",
                            "mosna sensitivity-analysis --log sensitivity_plan.log --working_dir /scratch/run",
                        ],
                    },
                    Block::Callout {
                        kind: CalloutKind::Note,
                        text: T::new(
                            "Both ways produce the same runs, the same sensitivity.csv and the \
                             same comparison figures, in the same directory: a grid run from \
                             the terminal can be opened in the interface afterwards.",
                            "Les deux façons produisent les mêmes runs, le même \
                             sensitivity.csv et les mêmes figures de comparaison, dans le même \
                             répertoire : une grille lancée depuis le terminal peut ensuite être \
                             ouverte dans l'interface.",
                        ),
                    },
                ],
            },
            Section {
                id: "architecture",
                title: T::new("How the analysis is organised", "Organisation de l'analyse"),
                blocks: vec![
                    Block::Paragraph(T::new(
                        "Your working directory is also your saving directory. Each step \
                         writes into it, and the next step reads what the previous one wrote.",
                        "Votre répertoire de travail est aussi votre répertoire de sauvegarde. \
                         Chaque étape y écrit, et l'étape suivante lit ce que la précédente a \
                         écrit.",
                    )),
                    Block::Code {
                        caption: T::new(
                            "What lands in the working directory",
                            "Ce qui atterrit dans le répertoire de travail",
                        ),
                        lines: vec![
                            "temp/net_dir_mosna/      nodes_*.parquet, edges_*.parquet",
                            "Tysserand_Network/       net_{patient}-{sample}.png and .html",
                            "Assortativity/           net_stat.csv and its figures",
                            "Niche_Analysis/          one folder per run, named 1-1-1, plus runs.json",
                            "temp/intermediate_files/ the aggregated features, kept between runs",
                            "                         with the projections and partitions inside",
                            "report.html              every figure above, on one page",
                        ],
                    },
                    Block::Paragraph(T::new(
                        "Under the three step buttons sit two more, side by side. Neither \
                         computes anything: they are what you do with a directory the steps \
                         have already filled.",
                        "Sous les trois boutons d'étape s'en trouvent deux autres, côte à \
                         côte. Aucun des deux ne calcule quoi que ce soit : ils servent à \
                         traiter un répertoire que les étapes ont déjà rempli.",
                    )),
                    Block::List(vec![
                        T::new(
                            "Generate report — walks the working directory and writes \
                             report.html next to the results. One tab per analysis; inside \
                             each, the figures about the whole cohort first and then one \
                             patient at a time; and a box at the top that filters everything \
                             by patient, by sample or by file name. Figures are shown small, \
                             several to a row; clicking one opens it large, and the chart \
                             inside it zooms and pans as it does anywhere else. Press it as \
                             often as you like: it replaces the previous report rather than \
                             adding to it.",
                            "Generate report — parcourt le répertoire de travail et écrit \
                             report.html à côté des résultats. Un onglet par analyse ; dans \
                             chacun, d'abord les figures qui portent sur toute la cohorte, \
                             puis un patient à la fois ; et en haut un champ qui filtre le \
                             tout par patient, par échantillon ou par nom de fichier. Les \
                             figures sont affichées en petit, plusieurs par ligne ; un clic \
                             en ouvre une en grand, et le graphique qu'elle contient se zoome \
                             et se déplace comme partout ailleurs. Appuyez autant de fois que \
                             voulu : il remplace le rapport précédent au lieu de s'y ajouter.",
                        ),
                        T::new(
                            "Plot all figures — draws every figure that the analyses run with \
                             « Without plotting figures » ticked (the box at the top of the \
                             Tysserand, Assortativity and Niche Analysis panels) set aside, \
                             from the first run on. Nothing is computed again: those runs \
                             wrote their tables and every other file as usual, and kept a \
                             full description of each figure. Clearing the temporary data \
                             does not remove those descriptions.",
                            "Plot all figures — dessine toutes les figures mises de côté par \
                             les analyses lancées avec « Without plotting figures » coché (la \
                             case en haut des panneaux Tysserand, Assortativity et Niche \
                             Analysis), depuis la première. Rien n'est recalculé : ces analyses \
                             ont écrit leurs tableaux et tous leurs autres fichiers comme \
                             d'habitude, et gardé une description complète de chaque figure. \
                             Vider les données temporaires ne supprime pas ces descriptions.",
                        ),
                        T::new(
                            "Clear temporary data — deletes the temp folder and the \
                             intermediate networks in it. The figures, the tables and the \
                             report are kept.",
                            "Clear temporary data — supprime le dossier temp et les réseaux \
                             intermédiaires qu'il contient. Les figures, les tableaux et le \
                             rapport sont conservés.",
                        ),
                    ]),
                    Block::Callout {
                        kind: CalloutKind::Tip,
                        text: T::new(
                            "Once step 1 has run you can clear the temporary files at any \
                             time, but steps 2 and 3 read them — clear them only when you are \
                             done. The report reads only the figures, so it can be generated \
                             before or after clearing, and either way describes what is left.",
                            "Une fois l'étape 1 passée, vous pouvez vider les fichiers \
                             temporaires à tout moment, mais les étapes 2 et 3 les lisent — ne \
                             les videz qu'une fois terminé. Le rapport ne lit que les figures : \
                             il peut être généré avant ou après le vidage, et décrit dans les \
                             deux cas ce qui reste.",
                        ),
                    },
                    Block::Image {
                        asset: "images/workflow.png",
                        caption: T::new("The analysis workflow", "Le déroulé de l'analyse"),
                    },
                ],
            },
        ],
    }
}

// ---------------------------------------------------------------------------
// Parameters
// ---------------------------------------------------------------------------

fn parameters() -> Chapter {
    Chapter {
        id: "parameters",
        title: T::new("Parameters", "Paramètres"),
        sections: vec![
            Section {
                id: "parameters-global",
                title: T::new("Shared parameters", "Paramètres communs"),
                blocks: vec![
                    Block::Paragraph(T::new(
                        "These five live in the Browser panel and are shared by the three \
                         steps, so they always agree on how your files are named.",
                        "Ces cinq paramètres se trouvent dans le panneau Browser et sont \
                         partagés par les trois étapes, qui s'accordent ainsi toujours sur le \
                         nommage de vos fichiers.",
                    )),
                    Block::Parameters(vec![
                        Row::new(
                            "Nodes directory",
                            "string",
                            T::new("Folder holding your spatial data.", "Dossier de vos données spatiales."),
                        ),
                        Row::new(
                            "Network directory",
                            "string",
                            T::new("Folder holding the nodes and edges.", "Dossier des noeuds et des arêtes."),
                        )
                        .details(T::new(
                            "Leave on Default to use what step 1 produced in the working directory.",
                            "Laissez sur Default pour utiliser ce que l'étape 1 a produit dans le \
                             répertoire de travail.",
                        )),
                        Row::new(
                            "Patient column name",
                            "string",
                            T::new(
                                "First level of division, for example patient.",
                                "Premier niveau de découpage, par exemple patient.",
                            ),
                        )
                        .details(T::new(
                            "It is also the prefix of the file names: patient-1_…",
                            "C'est aussi le préfixe des noms de fichiers : patient-1_…",
                        )),
                        Row::new(
                            "Sample column name",
                            "string or empty",
                            T::new(
                                "Second level of division, if there is one.",
                                "Second niveau de découpage, s'il existe.",
                            ),
                        )
                        .details(T::new(
                            "Leave empty when each patient has a single sample.",
                            "Laissez vide quand chaque patient n'a qu'un échantillon.",
                        )),
                        Row::new(
                            "Extension",
                            "string",
                            T::new("Format of the input files.", "Format des fichiers d'entrée."),
                        )
                        .option("csv", T::new("Comma-separated text.", "Texte séparé par des virgules."))
                        .option("tsv", T::new("Tab-separated text.", "Texte séparé par des tabulations."))
                        .option(
                            "parquet",
                            T::new(
                                "Columnar binary format: the fastest to read.",
                                "Format binaire en colonnes : le plus rapide à lire.",
                            ),
                        ),
                    ]),
                ],
            },
            Section {
                id: "parameters-tysserand",
                title: T::new("Step 1 — Tysserand", "Étape 1 — Tysserand"),
                blocks: vec![
                    Block::Paragraph(T::new(
                        "Each network is built in three moves: a Delaunay triangulation joins \
                         the cells, the edges that are long for the cells they join are \
                         trimmed, then any cell left with fewer than Min neighbors edges is \
                         reconnected. Edges method only chooses how that last reconnection is \
                         done.",
                        "Chaque réseau se construit en trois temps : une triangulation de \
                         Delaunay relie les cellules, les arêtes trop longues pour les cellules \
                         qu'elles relient sont coupées, puis toute cellule qui garde moins de \
                         Min neighbors arêtes est reconnectée. Edges method ne choisit que la \
                         façon de faire cette dernière reconnexion.",
                    )),
                    Block::Parameters(vec![
                        Row::new(
                            "X coordinates column",
                            "string",
                            T::new("Column of the X coordinate.", "Colonne de la coordonnée X."),
                        ),
                        Row::new(
                            "Y coordinates column",
                            "string",
                            T::new("Column of the Y coordinate.", "Colonne de la coordonnée Y."),
                        ),
                        Row::new(
                            "Phenotype column",
                            "string",
                            T::new("Column of each cell's phenotype.", "Colonne du phénotype de chaque cellule."),
                        )
                        .details(T::new(
                            "Used to colour the networks drawn for each sample.",
                            "Sert à colorer les réseaux tracés pour chaque échantillon.",
                        )),
                        Row::new(
                            "Edges method",
                            "string",
                            T::new(
                                "How cells left with too few neighbours are reconnected.",
                                "Comment sont reconnectées les cellules qui gardent trop peu de voisins.",
                            ),
                        )
                        .option(
                            "delaunay",
                            T::new(
                                "Gives them back their shortest edges of the untrimmed \
                                 triangulation, and shows the Delaunay trimming box.",
                                "Leur rend leurs arêtes les plus courtes de la triangulation non \
                                 coupée, et affiche le bloc Delaunay trimming.",
                            ),
                        )
                        .option(
                            "knn",
                            T::new(
                                "Joins them to their nearest neighbours. The trimming box is \
                                 hidden, but its values still apply.",
                                "Les relie à leurs plus proches voisines. Le bloc de coupe est \
                                 masqué, mais ses valeurs s'appliquent toujours.",
                            ),
                        ),
                        Row::new(
                            "Min neighbors",
                            "int",
                            T::new(
                                "Neighbours each cell keeps after trimming.",
                                "Voisins que chaque cellule garde après la coupe.",
                            ),
                        )
                        .details(T::new(
                            "Cells below it are reconnected, whatever Edges method says. A cell \
                             the triangulation cannot give that many neighbours, a corner of the \
                             tissue, is left as it is.",
                            "Les cellules en dessous sont reconnectées, quelle que soit Edges \
                             method. Une cellule à qui la triangulation ne peut pas donner autant \
                             de voisins, un coin du tissu, est laissée telle quelle.",
                        )),
                        Row::new(
                            "CPU",
                            "int or max",
                            T::new("Samples built at the same time.", "Échantillons construits en même temps."),
                        )
                        .option(
                            "1 … cores",
                            T::new(
                                "That many at once, capped by the number of samples.",
                                "Autant à la fois, plafonné par le nombre d'échantillons.",
                            ),
                        )
                        .option(
                            "max",
                            T::new("Every core: the default.", "Tous les coeurs : le défaut."),
                        )
                        .details(T::new(
                            "The networks do not depend on it, only the time does. The run log \
                             says how many CPU were used.",
                            "Les réseaux n'en dépendent pas, seul le temps change. Le journal du \
                             run indique combien de CPU ont été utilisés.",
                        )),
                    ]),
                    Block::Heading(T::new("Delaunay trimming", "Coupe des arêtes de Delaunay")),
                    Block::Paragraph(T::new(
                        "The triangulation also draws long edges across empty space and along \
                         the border of the tissue. For each cell, its reference length is its \
                         n-th shortest edge (Trim number of edges); every edge of that cell \
                         longer than Trim distance ratio × that length, and longer than Trim \
                         min distance, is removed. Example with the defaults: edges of 8, 10, \
                         11, 14, 25 and 40 give a threshold of 2 × 11 = 22, so 25 and 40 go.",
                        "La triangulation trace aussi de longues arêtes à travers les zones \
                         vides et le long du bord du tissu. Pour chaque cellule, la longueur de \
                         référence est sa n-ième arête la plus courte (Trim number of edges) ; \
                         toute arête de cette cellule plus longue que Trim distance ratio × \
                         cette longueur, et plus longue que Trim min distance, est retirée. \
                         Exemple avec les défauts : des arêtes de 8, 10, 11, 14, 25 et 40 donnent \
                         un seuil de 2 × 11 = 22, donc 25 et 40 partent.",
                    )),
                    Block::Parameters(vec![
                        Row::new(
                            "Trim distance ratio",
                            "float",
                            T::new(
                                "How much longer than the reference edge an edge may be.",
                                "De combien une arête peut dépasser l'arête de référence.",
                            ),
                        )
                        .details(T::new(
                            "Default 2, greater than 0. The most influential of the four: lower \
                             cuts more, from about 5 almost nothing is cut, below 1 even the \
                             reference edge goes.",
                            "Défaut 2, supérieur à 0. Le plus influent des quatre : plus bas coupe \
                             davantage, vers 5 presque rien n'est coupé, sous 1 même l'arête de \
                             référence part.",
                        )),
                        Row::new(
                            "Trim number of edges",
                            "int",
                            T::new(
                                "Which shortest edge is the reference: the n-th.",
                                "Quelle arête la plus courte sert de référence : la n-ième.",
                            ),
                        )
                        .details(T::new(
                            "Default 3, at least 1. A cell with this many edges or fewer is never \
                             trimmed. 1 cuts hard; keeping it equal to Min neighbors avoids \
                             cutting edges only to reconnect them.",
                            "Défaut 3, au moins 1. Une cellule qui a ce nombre d'arêtes ou moins \
                             n'est jamais coupée. 1 coupe fort ; l'égaler à Min neighbors évite de \
                             couper des arêtes pour les reconnecter ensuite.",
                        )),
                        Row::new(
                            "Trim min distance",
                            "float",
                            T::new(
                                "Edges shorter than this are never cut.",
                                "Les arêtes plus courtes ne sont jamais coupées.",
                            ),
                        )
                        .details(T::new(
                            "Default 0, no floor. In the unit of your coordinates, micrometres or \
                             pixels: compare it with a typical distance between neighbours.",
                            "Défaut 0, pas de plancher. Dans l'unité de vos coordonnées, \
                             micromètres ou pixels : comparez-la à la distance habituelle entre \
                             voisines.",
                        )),
                        Row::new(
                            "Trim distance",
                            "float or empty",
                            T::new(
                                "One cut-off for the whole sample, after the per-cell trimming.",
                                "Un seuil unique pour tout l'échantillon, après la coupe par cellule.",
                            ),
                        )
                        .details(T::new(
                            "Every edge at or above it is removed. Empty, the default, means none \
                             (tysserand's trim_dist). It only matters where every edge of a cell \
                             is long: holes, sparse regions, the border.",
                            "Toute arête de longueur supérieure ou égale est retirée. Vide, le \
                             défaut, signifie aucun seuil (le trim_dist de tysserand). Il ne \
                             change quelque chose que là où toutes les arêtes d'une cellule sont \
                             longues : trous, zones clairsemées, bord.",
                        )),
                    ]),
                    Block::Callout {
                        kind: CalloutKind::Note,
                        text: T::new(
                            "The defaults, 2, 3, 0 and no Trim distance, are those of tysserand \
                             0.6.0: they build the same networks as MOSNA in Python.",
                            "Les défauts, 2, 3, 0 et pas de Trim distance, sont ceux de tysserand \
                             0.6.0 : ils construisent les mêmes réseaux que MOSNA en Python.",
                        ),
                    },
                    Block::Callout {
                        kind: CalloutKind::Tip,
                        text: T::new(
                            "Trimming harder isolates more cells, which Min neighbors then \
                             reconnects. Change one setting at a time and look at one sample's \
                             network before running the cohort.",
                            "Couper plus fort isole plus de cellules, que Min neighbors reconnecte \
                             ensuite. Changez un réglage à la fois et regardez le réseau d'un \
                             échantillon avant de lancer la cohorte.",
                        ),
                    },
                ],
            },
            Section {
                id: "parameters-assortativity",
                title: T::new("Step 2 — Assortativity", "Étape 2 — Assortativité"),
                blocks: vec![Block::Parameters(vec![
                    Row::new(
                        "Phenotype column",
                        "string",
                        T::new("Column of each cell's phenotype.", "Colonne du phénotype de chaque cellule."),
                    ),
                    Row::new(
                        "Index",
                        "string",
                        T::new("Column identifying each cell.", "Colonne identifiant chaque cellule."),
                    )
                    .details(T::new(
                        "Leave on index to use the row order.",
                        "Laissez sur index pour utiliser l'ordre des lignes.",
                    )),
                    Row::new(
                        "Number of shuffle",
                        "int",
                        T::new(
                            "Randomisations building the null distribution.",
                            "Permutations construisant la distribution nulle.",
                        ),
                    )
                    .details(T::new(
                        "More is more precise and slower.",
                        "Davantage est plus précis et plus lent.",
                    )),
                    Row::new(
                        "Randomization diagnostic",
                        "bool",
                        T::new(
                            "Estimate the duration instead of running the analysis.",
                            "Estimer la durée au lieu de lancer l'analyse.",
                        ),
                    )
                    .option(
                        "True",
                        T::new(
                            "A short timing probe, to see how long the real run will take.",
                            "Une brève mesure de temps, pour savoir combien durera le vrai calcul.",
                        ),
                    )
                    .option("False", T::new("The full analysis.", "L'analyse complète.")),
                ])],
            },
            Section {
                id: "parameters-niches",
                title: T::new("Step 3 — Niche Analysis", "Étape 3 — Analyse de niches"),
                blocks: vec![
                    Block::Parameters(vec![
                        Row::new(
                            "Phenotype column",
                            "string",
                            T::new(
                                "Column of each cell's phenotype, to describe the niches.",
                                "Colonne du phénotype de chaque cellule, pour décrire les niches.",
                            ),
                        ),
                        Row::new(
                            "Column to aggregate",
                            "string or list",
                            T::new(
                                "Column or columns aggregated over each neighbourhood.",
                                "Colonne ou colonnes agrégées sur chaque voisinage.",
                            ),
                        )
                        .option(
                            "one column",
                            T::new(
                                "Categorical: one-hot encoded, one feature per phenotype.",
                                "Catégorielle : encodée en indicatrices, une caractéristique par \
                                 phénotype.",
                            ),
                        )
                        .option(
                            "several columns",
                            T::new(
                                "Numeric, genes for example: used as they are.",
                                "Numériques, des gènes par exemple : utilisées telles quelles.",
                            ),
                        ),
                        Row::new(
                            "Processing method",
                            "string",
                            T::new("Where the niches are called.", "Où les niches sont déterminées."),
                        )
                        .option(
                            "Aggregated nodes",
                            T::new(
                                "Once, over the pooled cohort: niches comparable across samples.",
                                "Une fois, sur la cohorte entière : des niches comparables d'un \
                                 échantillon à l'autre.",
                            ),
                        )
                        .option(
                            "Per sample",
                            T::new(
                                "Independently in each sample.",
                                "Indépendamment dans chaque échantillon.",
                            ),
                        ),
                        Row::new(
                            "Niches method",
                            "string",
                            T::new(
                                "How the neighbourhood features are computed.",
                                "Comment les caractéristiques de voisinage sont calculées.",
                            ),
                        )
                        .option(
                            "NAS",
                            T::new(
                                "Aggregates the attributes of each cell's neighbours.",
                                "Agrège les attributs des voisins de chaque cellule.",
                            ),
                        ),
                        Row::new(
                            "Plot Network",
                            "bool",
                            T::new(
                                "Redraw each network coloured by niche.",
                                "Redessiner chaque réseau coloré par niche.",
                            ),
                        ),
                        Row::new(
                            "X coordinates column for niches",
                            "string",
                            T::new("X column of that redraw.", "Colonne X de ce redessin."),
                        ),
                        Row::new(
                            "Y coordinates column for niches",
                            "string",
                            T::new("Y column of that redraw.", "Colonne Y de ce redessin."),
                        ),
                    ]),
                    Block::Heading(T::new("Aggregation", "Agrégation")),
                    Block::Paragraph(T::new(
                        "These settings, and those below, appear twice: once for the pooled \
                         analysis, once for the per-sample one. A parameter the chosen \
                         algorithm does not read is greyed out.",
                        "Ces réglages, et ceux qui suivent, apparaissent deux fois : pour \
                         l'analyse groupée et pour celle par échantillon. Un paramètre que \
                         l'algorithme choisi ne lit pas est grisé.",
                    )),
                    Block::Parameters(vec![
                        Row::new(
                            "order",
                            "string",
                            T::new("Depth of the neighbourhood.", "Profondeur du voisinage."),
                        )
                        .option("1", T::new("Direct neighbours.", "Les voisins directs."))
                        .option(
                            "2",
                            T::new(
                                "Also the neighbours of the neighbours.",
                                "Aussi les voisins des voisins.",
                            ),
                        ),
                        Row::new(
                            "stat_funcs",
                            "string",
                            T::new(
                                "Statistics taken over each neighbourhood.",
                                "Statistiques prises sur chaque voisinage.",
                            ),
                        )
                        .option(
                            "np.mean,np.std",
                            T::new(
                                "Mean and standard deviation: two features per column.",
                                "Moyenne et écart-type : deux caractéristiques par colonne.",
                            ),
                        )
                        .option(
                            "np.mean",
                            T::new("Mean alone: one per column.", "Moyenne seule : une par colonne."),
                        ),
                        Row::new(
                            "stat_names",
                            "list",
                            T::new(
                                "Column suffixes of those statistics.",
                                "Suffixes des colonnes de ces statistiques.",
                            ),
                        )
                        .details(T::new(
                            "Filled from stat_funcs, [mean, std] or [mean], and greyed out: it \
                             names the columns, it does not choose what is computed.",
                            "Rempli d'après stat_funcs, [mean, std] ou [mean], et grisé : il nomme \
                             les colonnes, il ne choisit pas ce qui est calculé.",
                        )),
                    ]),
                    Block::Heading(T::new("Reduction", "Réduction")),
                    Block::Parameters(vec![
                        Row::new(
                            "reducer_type",
                            "string",
                            T::new("Reduction before clustering.", "Réduction avant le regroupement."),
                        )
                        .option(
                            "umap",
                            T::new(
                                "Project the NAS features, then cluster the projection.",
                                "Projeter les caractéristiques NAS, puis regrouper la projection.",
                            ),
                        )
                        .option(
                            "none",
                            T::new(
                                "Cluster the NAS features as they are. The reduction settings \
                                 are greyed out and no projection is drawn.",
                                "Regrouper les caractéristiques NAS telles quelles. Les réglages \
                                 de réduction sont grisés et aucune projection n'est tracée.",
                            ),
                        ),
                        Row::new(
                            "umap_mode",
                            "string",
                            T::new("Which UMAP is reproduced.", "Quelle UMAP est reproduite."),
                        )
                        .option(
                            "umap-learn",
                            T::new(
                                "Python's umap-learn, on the features themselves, from a \
                                 spectral start. The default. Defaults: 15 neighbours, \
                                 euclidean, min_dist 0.1.",
                                "umap-learn de Python, sur les caractéristiques elles-mêmes, \
                                 depuis un départ spectral. Le défaut. Défauts : 15 voisins, \
                                 euclidean, min_dist 0.1.",
                            ),
                        )
                        .option(
                            "seurat",
                            T::new(
                                "R Seurat's chain: the variable features, ScaleData (centre, \
                                 scale, clip at 10), PCA, then RunUMAP with uwot on the first \
                                 n_pcs components, Annoy neighbours ported as RAnnoy. Defaults: \
                                 30 neighbours, cosine, min_dist 0.3.",
                                "La chaîne de Seurat sous R : les caractéristiques variables, \
                                 ScaleData (centrage, réduction, plafond à 10), ACP, puis RunUMAP \
                                 avec uwot sur les n_pcs premières composantes, voisins par Annoy \
                                 porté sous le nom RAnnoy. Défauts : 30 voisins, cosine, min_dist \
                                 0.3.",
                            ),
                        )
                        .details(T::new(
                            "Choosing a mode fills n_neighbors, metric and min_dist with its \
                             defaults; they stay editable. A configuration without the key runs \
                             umap-learn.",
                            "Choisir un mode remplit n_neighbors, metric et min_dist avec ses \
                             défauts, qui restent modifiables. Une configuration sans la clé \
                             tourne avec umap-learn.",
                        )),
                        Row::new(
                            "select_nb_of_most_variable_features",
                            "int or empty",
                            T::new(
                                "Seurat: the most variable NAS features kept before ScaleData.",
                                "Seurat : les caractéristiques NAS les plus variables gardées avant \
                                 ScaleData.",
                            ),
                        )
                        .option(
                            "empty",
                            T::new("Every feature: the default.", "Toutes les caractéristiques : le défaut."),
                        )
                        .option(
                            "N",
                            T::new(
                                "The N features ranked first by FindVariableFeatures (vst), at most \
                                 the columns to aggregate × the statistics.",
                                "Les N caractéristiques classées en tête par FindVariableFeatures \
                                 (vst), au plus les colonnes à agréger × les statistiques.",
                            ),
                        )
                        .details(T::new(
                            "The selection runs on the NAS table, after the aggregation, over the \
                             whole cohort: the mean and variance of every feature, a loess of log \
                             variance on log mean (span 0.3), then the variance of the values \
                             standardised by that trend and clipped at √cells. The features whose \
                             variance most exceeds what their mean predicts are kept. The table \
                             itself keeps every feature; only what Seurat reduces changes. \
                             Seurat's own default is 2000. Greyed out in umap-learn mode and \
                             without a reduction. The statistics are written next to the \
                             projection, in reduction_N.variable_features.csv. Formerly \
                             n_variable_features, still read.",
                            "La sélection porte sur la table NAS, après l'agrégation, sur toute la \
                             cohorte : moyenne et variance de chaque caractéristique, loess du log \
                             de la variance sur le log de la moyenne (span 0.3), puis variance des \
                             valeurs standardisées par cette tendance et plafonnées à √cellules. \
                             Les caractéristiques dont la variance dépasse le plus ce que leur \
                             moyenne prédit sont gardées. La table garde toutes ses \
                             caractéristiques ; seul ce que réduit Seurat change. Le défaut de \
                             Seurat est 2000. Grisé en mode umap-learn et sans réduction. Les \
                             statistiques sont écrites à côté de la projection, dans \
                             reduction_N.variable_features.csv. Anciennement n_variable_features, \
                             toujours lu.",
                        )),
                        Row::new(
                            "CPU",
                            "int or max",
                            T::new("Threads of the reduction.", "Threads de la réduction."),
                        )
                        .option(
                            "1 … cores",
                            T::new(
                                "That many threads. The embedding does not depend on it, only the \
                                 time does. Default: every core.",
                                "Autant de threads. Le plongement n'en dépend pas, seul le temps \
                                 change. Défaut : tous les coeurs.",
                            ),
                        )
                        .option(
                            "max",
                            T::new(
                                "Every core and, in seurat mode, uwot's gradient descent on them \
                                 too (n_sgd_threads > 1): faster, but the embedding changes from \
                                 run to run.",
                                "Tous les coeurs et, en mode seurat, la descente de gradient \
                                 d'uwot sur eux aussi (n_sgd_threads > 1) : plus rapide, mais le \
                                 plongement change d'un run à l'autre.",
                            ),
                        )
                        .details(T::new(
                            "umap-learn parallelises the neighbour search and the descent; seurat \
                             parallelises ScaleData, the PCA, RAnnoy and the fuzzy graph. The run \
                             log says how many CPU were used.",
                            "umap-learn parallélise la recherche des voisins et la descente ; \
                             seurat parallélise ScaleData, l'ACP, RAnnoy et le graphe flou. Le \
                             journal du run indique combien de CPU ont été utilisés.",
                        )),
                        Row::new(
                            "dim_clust",
                            "int",
                            T::new(
                                "Dimensions of the projection the clusterer reads.",
                                "Dimensions de la projection que lit le regroupement.",
                            ),
                        ),
                        Row::new(
                            "n_neighbors",
                            "int",
                            T::new("Size of UMAP's neighbourhood.", "Taille du voisinage d'UMAP."),
                        )
                        .details(T::new(
                            "The cell itself included, as in umap-learn. Larger favours the global \
                             structure. It also caps k_cluster, so leiden reads it even without a \
                             reduction.",
                            "La cellule elle-même comprise, comme dans umap-learn. Plus grand \
                             favorise la structure globale. Il plafonne aussi k_cluster : leiden le \
                             lit même sans réduction.",
                        )),
                        Row::new(
                            "metric",
                            "string",
                            T::new("Distance UMAP compares cells with.", "Distance avec laquelle UMAP compare les cellules."),
                        )
                        .option("euclidean", T::new("Straight-line distance.", "Distance en ligne droite."))
                        .option("manhattan", T::new("Sum of the differences.", "Somme des écarts."))
                        .option(
                            "cosine",
                            T::new(
                                "Angle between profiles, whatever their size.",
                                "Angle entre les profils, quelle que soit leur taille.",
                            ),
                        ),
                        Row::new(
                            "min_dist",
                            "float",
                            T::new(
                                "How tightly UMAP packs the points.",
                                "À quel point UMAP tasse les points.",
                            ),
                        )
                        .details(T::new("Smaller gives tighter groups.", "Plus petit donne des groupes plus serrés.")),
                        Row::new(
                            "n_pcs",
                            "int",
                            T::new(
                                "Seurat: principal components UMAP runs on.",
                                "Seurat : composantes principales sur lesquelles tourne UMAP.",
                            ),
                        )
                        .details(T::new(
                            "RunUMAP's dims = 1:n_pcs, default 30. At most 50, and at most the \
                             features reduced minus one. Greyed out in umap-learn mode.",
                            "Le dims = 1:n_pcs de RunUMAP, 30 par défaut. Au plus 50, et au plus \
                             les caractéristiques réduites moins une. Grisé en mode umap-learn.",
                        )),
                    ]),
                    Block::Heading(T::new("Clustering", "Regroupement")),
                    Block::Parameters(vec![
                        Row::new(
                            "clusterer_type",
                            "string",
                            T::new("Algorithm that calls the niches.", "Algorithme qui détermine les niches."),
                        )
                        .option(
                            "leiden",
                            T::new(
                                "Communities of a k-nearest-neighbour graph; set by resolution.",
                                "Communautés d'un graphe des k plus proches voisins ; réglé par \
                                 resolution.",
                            ),
                        )
                        .option(
                            "gmm",
                            T::new(
                                "Gaussian mixture of n_clusters components.",
                                "Mélange gaussien de n_clusters composantes.",
                            ),
                        )
                        .option(
                            "spectral",
                            T::new(
                                "Spectral clustering into n_clusters groups.",
                                "Regroupement spectral en n_clusters groupes.",
                            ),
                        ),
                        Row::new(
                            "n_clusters",
                            "int",
                            T::new("Number of niches (gmm, spectral).", "Nombre de niches (gmm, spectral)."),
                        ),
                        Row::new(
                            "resolution",
                            "float",
                            T::new("Granularity of Leiden.", "Granularité de Leiden."),
                        )
                        .details(T::new(
                            "Lower gives fewer niches, higher gives more.",
                            "Plus bas donne moins de niches, plus haut en donne davantage.",
                        )),
                        Row::new(
                            "k_cluster",
                            "int",
                            T::new(
                                "Neighbours of the graph Leiden partitions.",
                                "Voisins du graphe que partitionne Leiden.",
                            ),
                        ),
                        Row::new(
                            "min_cluster_size",
                            "int",
                            T::new("Smallest niche HDBSCAN reports.", "Plus petite niche que signale HDBSCAN."),
                        )
                        .details(T::new(
                            "Below 1 it is a fraction of the cohort. Unused: HDBSCAN has no CPU \
                             implementation.",
                            "Sous 1, c'est une fraction de la cohorte. Inutilisé : HDBSCAN n'a pas \
                             d'implémentation CPU.",
                        )),
                        Row::new(
                            "normalize",
                            "string",
                            T::new(
                                "Rescaling of the niche composition in the figures.",
                                "Remise à l'échelle de la composition des niches dans les figures.",
                            ),
                        )
                        .details(T::new(
                            "total, niche, obs, clr or niche&obs; all draws one figure per \
                             variant.",
                            "total, niche, obs, clr ou niche&obs ; all trace une figure par \
                             variante.",
                        )),
                    ]),
                ],
            },
        ],
    }
}

// ---------------------------------------------------------------------------
// Results
// ---------------------------------------------------------------------------

fn results() -> Chapter {
    Chapter {
        id: "results",
        title: T::new("Reading the results", "Lire les résultats"),
        sections: vec![
            Section {
                id: "results-assortativity",
                title: T::new("Assortativity", "Assortativité"),
                blocks: vec![
                    Block::Paragraph(T::new(
                        "Assortativity asks whether cells of a given type sit next to their \
                         own kind more often than chance would give. The answer is compared \
                         against a null obtained by shuffling the phenotypes while keeping the \
                         network fixed.",
                        "L'assortativité demande si les cellules d'un type donné voisinent avec \
                         leurs semblables plus souvent que le hasard ne le voudrait. La réponse \
                         est comparée à un modèle nul obtenu en permutant les phénotypes tout \
                         en gardant le réseau fixe.",
                    )),
                    Block::List(vec![
                        T::new(
                            "A positive z-score means the pair is adjacent more often than \
                             chance: the two types cluster together in the tissue.",
                            "Un z-score positif signifie que la paire est adjacente plus \
                             souvent que le hasard : les deux types se regroupent dans le \
                             tissu.",
                        ),
                        T::new(
                            "A negative one means they avoid each other.",
                            "Un z-score négatif signifie qu'ils s'évitent.",
                        ),
                        T::new(
                            "Around zero means the arrangement is indistinguishable from \
                             chance.",
                            "Autour de zéro, l'agencement est indiscernable du hasard.",
                        ),
                    ]),
                    Block::Callout {
                        kind: CalloutKind::Note,
                        text: T::new(
                            "Grey cells in a heatmap are pairs that never occur together in \
                             that sample, so no score can be computed. They are not zeros.",
                            "Les cases grises d'une carte de chaleur sont des paires qui ne \
                             coexistent jamais dans cet échantillon : aucun score ne peut être \
                             calculé. Ce ne sont pas des zéros.",
                        ),
                    },
                    Block::Paragraph(T::new(
                        "The table itself is written to Assortativity/net_stat.csv, one row \
                         per sample, so you can take it into any other tool.",
                        "La table elle-même est écrite dans Assortativity/net_stat.csv, une \
                         ligne par échantillon, pour être reprise dans n'importe quel autre \
                         outil.",
                    )),
                ],
            },
            Section {
                id: "results-niches",
                title: T::new("Niches", "Niches"),
                blocks: vec![
                    Block::Paragraph(T::new(
                        "A niche is a recurring kind of neighbourhood. Each cell is described \
                         by what surrounds it, those descriptions are projected into a few \
                         dimensions, and the projection is clustered.",
                        "Une niche est un type de voisinage récurrent. Chaque cellule est \
                         décrite par ce qui l'entoure, ces descriptions sont projetées en \
                         quelques dimensions, et la projection est regroupée.",
                    )),
                    Block::List(vec![
                        T::new(
                            "The composition heatmap says what each niche is made of.",
                            "La carte de composition indique de quoi chaque niche est faite.",
                        ),
                        T::new(
                            "The histogram says how many cells each niche holds.",
                            "L'histogramme indique combien de cellules chaque niche contient.",
                        ),
                        T::new(
                            "The projection shows the niches as they were separated.",
                            "La projection montre les niches telles qu'elles ont été séparées.",
                        ),
                    ]),
                    Block::Paragraph(T::new(
                        "The niche of every cell is written back into the network files, so \
                         the networks can be redrawn coloured by niche and the labels can be \
                         reused elsewhere.",
                        "La niche de chaque cellule est réécrite dans les fichiers réseau : les \
                         réseaux peuvent donc être redessinés colorés par niche, et les \
                         étiquettes réutilisées ailleurs.",
                    )),
                    Block::Callout {
                        kind: CalloutKind::Tip,
                        text: T::new(
                            "A run's folder is named after the three things it was computed \
                             from, and those three numbers are also where the files are: \
                             1-2-3 was computed from \
                             temp/intermediate_files/var_aggreg-1/reduction-2/clustering_3.parquet, \
                             sitting beside the projection it came from, inside the \
                             aggregation that projection came from. Its labels are written back \
                             into the network files as a niches_1-2-3 column. runs.json says \
                             what each number was tried with. A zero in the middle means no reduction. \
                             Changing one setting only renumbers the stages below it; the \
                             others are read back instead of being computed again.",
                            "Le dossier d'un calcul est nommé d'après les trois éléments dont \
                             il sort, et ces trois numéros sont aussi l'emplacement des \
                             fichiers : 1-2-3 vient de \
                             temp/intermediate_files/var_aggreg-1/reduction-2/clustering_3.parquet, \
                             posé à côté de la projection dont il sort, dans l'agrégation dont \
                             cette projection sort. Ses étiquettes sont réécrites dans les \
                             fichiers réseau sous la colonne niches_1-2-3. runs.json dit avec \
                             quels réglages chaque numéro a été essayé. Un zéro au milieu signifie aucune réduction. Changer un \
                             réglage ne renumérote que les étages en dessous ; les autres sont \
                             relus au lieu d'être recalculés.",
                        ),
                    },
                ],
            },
        ],
    }
}

// ---------------------------------------------------------------------------
// Credits
// ---------------------------------------------------------------------------

/// The crates the project stands on.
///
/// Checked against the manifests by `tests/credits.rs`: a dependency that is
/// added without being cited, or cited after being dropped, fails the build.
/// Versions are deliberately not repeated here — they live in `Cargo.toml`,
/// and a number copied into prose is a number that goes out of date.
fn credits() -> Chapter {
    Chapter {
        id: "credits",
        title: T::new("Credits", "Remerciements"),
        sections: vec![
            Section {
                id: "credits-intro",
                title: T::new("What this is built on", "Ce sur quoi c'est bâti"),
                blocks: vec![
                    Block::Paragraph(T::new(
                        "MOSNA is written in Rust and depends on the work below. Each entry \
                         says what the project actually uses it for, so this is a record of \
                         debts rather than a list of names.",
                        "MOSNA est écrit en Rust et repose sur le travail qui suit. Chaque \
                         entrée dit ce que le projet en fait réellement : c'est un relevé de \
                         dettes, pas une liste de noms.",
                    )),
                    Block::Paragraph(T::new(
                        "Versions are not repeated here. They are in Cargo.toml, and a number \
                         copied into prose is a number that goes out of date.",
                        "Les versions ne sont pas répétées ici. Elles sont dans Cargo.toml, et \
                         un numéro recopié dans un texte est un numéro qui se périme.",
                    )),
                    Block::Callout {
                        kind: CalloutKind::Note,
                        text: T::new(
                            "This page is checked against the manifests by the test suite: a \
                             dependency added without being credited, or credited after being \
                             dropped, fails the build.",
                            "Cette page est confrontée aux manifestes par la suite de tests : \
                             une dépendance ajoutée sans être créditée, ou créditée après avoir \
                             été retirée, fait échouer la compilation.",
                        ),
                    },
                ],
            },
            Section {
                id: "credits-interface",
                title: T::new("Interface", "Interface"),
                blocks: vec![Block::Citations(vec![
                    C::new("egui", T::new(
                        "The immediate-mode toolkit every panel, button and table is drawn with. \
                         It replaces PySide6, and its immediate mode is why the interface has no \
                         widget tree to keep in sync with the configuration.",
                        "La boîte à outils en mode immédiat avec laquelle sont dessinés tous les \
                         panneaux, boutons et tableaux. Elle remplace PySide6, et son mode \
                         immédiat explique que l'interface n'ait aucun arbre de widgets à tenir \
                         synchronisé avec la configuration.")),
                    C::new("eframe", T::new(
                        "Carries egui to a real window: it opens it, runs the event loop, and \
                         picks a graphics backend, which is what lets the same code run on Linux \
                         and on Windows.",
                        "Porte egui jusqu'à une vraie fenêtre : il l'ouvre, fait tourner la \
                         boucle d'événements et choisit un backend graphique — ce qui permet au \
                         même code de tourner sous Linux et sous Windows.")),
                    C::new("egui_extras", T::new(
                        "Two things egui itself does not carry: the tables of the manual's \
                         parameter pages, and the image loaders that display the figures an \
                         analysis produced.",
                        "Deux choses qu'egui ne porte pas lui-même : les tableaux des pages de \
                         paramètres du manuel, et les chargeurs d'images qui affichent les \
                         figures produites par une analyse.")),
                    C::new("rfd", T::new(
                        "The native folder chooser behind the working-directory button. A \
                         hand-drawn file browser would be a worse version of the one the system \
                         already has.",
                        "Le sélecteur de dossier natif derrière le bouton du répertoire de \
                         travail. Un explorateur dessiné à la main serait une version moins bonne \
                         de celui que le système fournit déjà.")),
                    C::new("image", T::new(
                        "Decodes the figures for display, and converts the .ico logo into the \
                         PNG the freedesktop icon theme expects at install time.",
                        "Décode les figures pour l'affichage, et convertit le logo .ico en le PNG \
                         qu'attend le thème d'icônes freedesktop au moment de l'installation.")),
                ])],
            },
            Section {
                id: "credits-data",
                title: T::new(
                    "Reading and writing data",
                    "Lecture et écriture des données",
                ),
                blocks: vec![
                    Block::Paragraph(T::new(
                        "Arrow rather than a dataframe engine, deliberately: what matters when \
                         reading a file the Python wrote is that the column types come back \
                         exactly as they went in.",
                        "Arrow plutôt qu'un moteur de dataframes, délibérément : ce qui compte en \
                         lisant un fichier écrit par le Python, c'est que les types de colonnes \
                         reviennent exactement tels qu'ils sont partis.",
                    )),
                    Block::Citations(vec![
                        C::new("arrow-array", T::new(
                            "The columnar arrays every table in the project is made of, and the \
                             typed access that keeps a float column a float column.",
                            "Les tableaux en colonnes dont sont faites toutes les tables du \
                             projet, et l'accès typé qui garde une colonne de flottants telle \
                             qu'elle est.")),
                        C::new("arrow-schema", T::new(
                            "The description of what a table's columns are called and what they \
                             hold, which is what a round trip through parquet has to preserve.",
                            "La description du nom et du contenu des colonnes d'une table, ce \
                             qu'un aller-retour en parquet doit préserver.")),
                        C::new("arrow-cast", T::new(
                            "Converts between column types when a CSV column read as text turns \
                             out to be numbers.",
                            "Convertit entre types de colonnes quand une colonne CSV lue comme du \
                             texte se révèle être des nombres.")),
                        C::new("arrow-select", T::new(
                            "Takes rows and concatenates batches, which is how a sample is \
                             filtered out of a cohort without copying it column by column.",
                            "Prélève des lignes et concatène des lots : c'est ainsi qu'un \
                             échantillon est extrait d'une cohorte sans être recopié colonne par \
                             colonne.")),
                        C::new("parquet", T::new(
                            "Reads and writes the format the pipelines exchange, so a file \
                             written by this implementation opens in pandas and the other way \
                             round.",
                            "Lit et écrit le format que s'échangent les pipelines : un fichier \
                             écrit par cette implémentation s'ouvre dans pandas, et \
                             réciproquement.")),
                        C::new("csv", T::new(
                            "Reads the CSV and TSV inputs, with the same treatment of blank \
                             lines and empty cells that pandas applies.",
                            "Lit les entrées CSV et TSV, avec le même traitement des lignes vides \
                             et des cellules vides que celui de pandas.")),
                        C::new("serde", T::new(
                            "The serialisation traits the configuration model and the benchmark \
                             fingerprints are built on.",
                            "Les traits de sérialisation sur lesquels reposent le modèle de \
                             configuration et les empreintes du banc d'essai.")),
                        C::new("serde_yaml", T::new(
                            "Parses configuration.yaml. The emitter is written by hand instead, \
                             to reproduce PyYAML's formatting byte for byte.",
                            "Analyse configuration.yaml. L'écriture, elle, est faite à la main \
                             pour reproduire la mise en forme de PyYAML octet pour octet.")),
                        C::new("serde_json", T::new(
                            "Stores the benchmark's golden references, in a form whose diff \
                             names the stage that moved.",
                            "Stocke les références golden du banc d'essai, sous une forme dont le \
                             diff nomme l'étape qui a bougé.")),
                        C::new("indexmap", T::new(
                            "A map that remembers its insertion order, which is what lets the \
                             configuration be rewritten with its keys in the order the user's \
                             file had them.",
                            "Une table qui se souvient de son ordre d'insertion : c'est ce qui \
                             permet de réécrire la configuration avec ses clés dans l'ordre du \
                             fichier de l'utilisateur.")),
                    ]),
                ],
            },
            Section {
                id: "credits-science",
                title: T::new("The scientific core", "Le coeur scientifique"),
                blocks: vec![
                    Block::Paragraph(T::new(
                        "There is no LAPACK and no BLAS here. The linear algebra the analysis \
                         needs — a symmetric eigensolver, a Cholesky factorisation, k-means — is \
                         written out in mosna-core, sized for the small dense matrices that \
                         actually occur, which is also what keeps the Windows build free of a \
                         Fortran toolchain.",
                        "Il n'y a ici ni LAPACK ni BLAS. L'algèbre linéaire dont l'analyse a \
                         besoin — solveur propre symétrique, factorisation de Cholesky, k-moyennes \
                         — est écrite dans mosna-core, dimensionnée pour les petites matrices \
                         denses qui apparaissent réellement, ce qui dispense aussi la \
                         construction Windows d'une chaîne Fortran.",
                    )),
                    Block::Citations(vec![
                        C::new("delaunator", T::new(
                            "The Delaunay triangulation that turns a cloud of cells into a \
                             spatial network — the first step of every analysis.",
                            "La triangulation de Delaunay qui transforme un nuage de cellules en \
                             réseau spatial : la première étape de toute analyse.")),
                        C::new("robust", T::new(
                            "Exact geometric predicates. They tell when four cells lie exactly \
                             on one circle, where the triangulation is ambiguous, so that the \
                             network matches the one tysserand builds in Python.",
                            "Prédicats géométriques exacts. Ils détectent quand quatre cellules \
                             sont exactement sur un même cercle, là où la triangulation est \
                             ambiguë, pour que le réseau soit celui que tysserand construit en \
                             Python.")),
                        C::new("kiddo", T::new(
                            "The k-d tree behind nearest-neighbour queries, which is what makes \
                             the knn edge method and the relinking of isolated cells fast enough \
                             to be practical.",
                            "L'arbre k-d derrière les requêtes de plus proches voisins : c'est ce \
                             qui rend la méthode knn et la reconnexion des cellules isolées assez \
                             rapides pour être utilisables.")),
                        C::new("ndarray", T::new(
                            "The multidimensional arrays the neighbourhood features and the \
                             mixing matrices are held in.",
                            "Les tableaux multidimensionnels dans lesquels sont tenues les \
                             caractéristiques de voisinage et les matrices de mixage.")),
                        C::new("rayon", T::new(
                            "Runs the samples of a cohort in parallel, and the permutations of \
                             the assortativity null. Its work stealing is why a run uses every \
                             core without the pipelines knowing how many there are.",
                            "Fait tourner en parallèle les échantillons d'une cohorte et les \
                             permutations du modèle nul d'assortativité. Son vol de travail \
                             explique qu'un calcul occupe tous les coeurs sans que les pipelines \
                             sachent combien il y en a.")),
                        C::new("fs2", T::new(
                            "The file lock two niche analyses take before touching the run \
                             register or writing their labels back. It is what lets a working \
                             directory be swept over without one run silently overwriting \
                             another.",
                            "Le verrou de fichier que prennent deux analyses de niche avant de \
                             toucher au registre des essais ou d'écrire leurs étiquettes. C'est \
                             ce qui permet de balayer un répertoire de travail sans qu'un essai \
                             en écrase un autre en silence.")),
                        C::new("rand", T::new(
                            "The random number interface every stochastic step draws through.",
                            "L'interface de génération aléatoire par laquelle passe chaque étape \
                             stochastique.")),
                        C::new("rand_chacha", T::new(
                            "The generator itself. Chosen because it is reproducible across \
                             platforms and versions: a per-index seed is what lets a result be \
                             independent of how many threads ran, which the Python cannot \
                             promise.",
                            "Le générateur lui-même. Choisi parce qu'il est reproductible d'une \
                             plateforme et d'une version à l'autre : une graine par indice est ce \
                             qui rend un résultat indépendant du nombre de threads, ce que le \
                             Python ne peut pas promettre.")),
                        C::new("rand_distr", T::new(
                            "The non-uniform distributions the samplers need, the normal one \
                             above all.",
                            "Les lois non uniformes dont ont besoin les tirages, la loi normale \
                             en premier lieu.")),
                        C::new("xy", T::new(
                            "Draws every figure: the networks, the assortativity heatmaps, the \
                             niche compositions and the projections. A Python package, and the \
                             one place in this application that is not Rust — it produces the \
                             interactive chart and the image from a single description, which is \
                             what lets the report be explored rather than only looked at.",
                            "Dessine toutes les figures : réseaux, cartes de chaleur \
                             d'assortativité, compositions de niches et projections. Un paquet \
                             Python, et le seul endroit de cette application qui ne soit pas du \
                             Rust — il produit le graphique interactif et l'image à partir d'une \
                             seule description, ce qui permet d'explorer le rapport et pas \
                             seulement de le regarder.")),
                        C::new("numpy", T::new(
                            "Reads the arrays the analyses hand the renderer. The coordinates of \
                             a hundred thousand cells are written as raw doubles and read back \
                             in one call, which is what keeps drawing a cohort quick.",
                            "Lit les tableaux que les analyses transmettent au moteur de rendu. \
                             Les coordonnées de cent mille cellules sont écrites en réels bruts \
                             et relues en un appel, ce qui garde le dessin d'une cohorte \
                             rapide.")),
                    ]),
                ],
            },
            Section {
                id: "credits-plumbing",
                title: T::new("Plumbing", "Plomberie"),
                blocks: vec![Block::Citations(vec![
                    C::new("anyhow", T::new(
                        "Carries an error up to whoever can report it, keeping the chain of \
                         causes that says which file and which stage failed.",
                        "Fait remonter une erreur jusqu'à qui saura la signaler, en conservant la \
                         chaîne de causes qui dit quel fichier et quelle étape ont échoué.")),
                    C::new("thiserror", T::new(
                        "Declares the error types the library crates expose, so a caller can \
                         match on what went wrong instead of reading a message.",
                        "Déclare les types d'erreur qu'exposent les caisses bibliothèques, pour \
                         qu'un appelant puisse filtrer sur ce qui a échoué plutôt que lire un \
                         message.")),
                    C::new("clap", T::new(
                        "Parses the command line of both the analysis binary and the installer, \
                         including the underscore in --working_dir that the Python used.",
                        "Analyse la ligne de commande du binaire d'analyse et de l'installeur, y \
                         compris le tiret bas de --working_dir hérité du Python.")),
                    C::new("indicatif", T::new(
                        "The progress bars of mosna sensitivity-analysis in a terminal: the \
                         grid, and the run in progress.",
                        "Les barres de progression de mosna sensitivity-analysis dans un \
                         terminal : la grille, et le run en cours.")),
                    C::new("regex", T::new(
                        "Recognises the sample identifiers in file names, and the \
                         [QT_PROGRESS] lines the interface reads from the analysis process.",
                        "Reconnaît les identifiants d'échantillon dans les noms de fichiers, et \
                         les lignes [QT_PROGRESS] que l'interface lit du processus d'analyse.")),
                    C::new("log", T::new(
                        "The logging facade. Declared and wired through the crates, but nothing \
                         installs a logger yet — recorded honestly here rather than left as an \
                         implied capability.",
                        "La façade de journalisation. Déclarée et traversant les caisses, mais \
                         aucun logger n'est encore installé — consigné ici honnêtement plutôt que \
                         laissé comme une capacité sous-entendue.")),
                    C::new("env_logger", T::new(
                        "The logger that would back it, reserved for the day a long run needs to \
                         be diagnosed from its output. Not yet installed either.",
                        "Le logger qui la servirait, réservé pour le jour où un long calcul devra \
                         être diagnostiqué depuis sa sortie. Pas encore installé non plus.")),
                ])],
            },
            Section {
                id: "credits-testing",
                title: T::new("Testing", "Tests"),
                blocks: vec![
                    Block::Paragraph(T::new(
                        "The project was written test first throughout. These are what that \
                         rests on.",
                        "Le projet a été écrit en commençant par les tests, du début à la fin. \
                         Voici ce sur quoi cela repose.",
                    )),
                    Block::Citations(vec![
                        C::new("proptest", T::new(
                            "Property-based testing: it invents inputs rather than taking the \
                             ones an author thought of, and shrinks a failure to its smallest \
                             form. It is what found the file-name decoder failing silently on an \
                             identifier that spelt part of a separator.",
                            "Tests par propriétés : il invente les entrées au lieu de prendre \
                             celles auxquelles un auteur a pensé, et réduit un échec à sa forme \
                             la plus simple. C'est lui qui a trouvé le décodeur de noms de \
                             fichiers échouant silencieusement sur un identifiant contenant une \
                             partie d'un séparateur.")),
                        C::new("approx", T::new(
                            "Compares floating-point results with a stated tolerance, so a test \
                             says how close is close enough instead of pretending arithmetic is \
                             exact.",
                            "Compare des résultats flottants avec une tolérance affichée : un \
                             test dit ainsi ce qu'il considère comme assez proche, au lieu de \
                             faire comme si l'arithmétique était exacte.")),
                        C::new("tempfile", T::new(
                            "Gives every test that touches the disk its own directory, cleaned \
                             up afterwards. It is also what keeps the installer's tests off the \
                             real desktop.",
                            "Donne à chaque test qui touche au disque son propre dossier, nettoyé \
                             ensuite. C'est aussi ce qui tient les tests de l'installeur à l'écart \
                             du vrai bureau.")),
                    ]),
                    Block::Paragraph(T::new(
                        "And the tools around them: rustfmt for the formatting, clippy for the \
                         lints, and GitHub Actions to run all of it on Linux and Windows before \
                         a change lands.",
                        "Et les outils autour : rustfmt pour la mise en forme, clippy pour les \
                         analyses, et GitHub Actions pour exécuter le tout sous Linux et Windows \
                         avant qu'un changement n'entre.",
                    )),
                ],
            },
        ],
    }
}
