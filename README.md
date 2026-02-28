### Pipeline Radar Météo-France (Python & Rust)
(English version below)

Ce projet orchestre le téléchargement, le décodage ultra-rapide (via Rust) et la visualisation cartographique des données radar au format BUFR fournies par l'API publique de Météo-France.

### Finalité et Performances
L'objectif principal de ce projet était de surmonter les limites de performance liées au décodage de fichiers météorologiques binaires complexes (BUFR) en pur Python.
L'intégration d'un module de décodage natif en Rust a permis des gains de performance massifs :
- Temps de décodage d'une mosaïque en pur Python : ~46 secondes en moyenne.
- Temps de décodage avec le module Rust (PyO3) : ~2,3 secondes en moyenne.

Le traitement des données brutes est désormais quasi-instantané. La génération des cartes au format PNG (via Matplotlib/Cartopy) reste l'étape la plus chronophage du pipeline actuel, mais l'extraction de la donnée, elle, est optimisée pour le temps réel.

### Comment ça fonctionne ?
Le pipeline est divisé en 4 modules principaux :
- Downloader (downloader.py) : Interroge l'API Météo-France, télécharge la dernière mosaïque radar compressée (.bufr.gz) et la décompresse. Il gère également la mise en cache pour éviter les téléchargements redondants.
- Decoder (Rust / lib.rs) : Un module natif codé en Rust (utilisant PyO3) qui scanne le fichier binaire à très haute vitesse pour trouver la signature de la grille radar, extraire la référence dynamique et décoder les millions de pixels.
- Processor (processor.py) : Fait le pont entre les données brutes décodées par Rust et Python. Il structure les données sous forme de matrices NumPy et les sauvegarde aux formats .npz et .h5 (HDF5) pour l'archivage.
- Visualizer (visualizer.py) : Génère une carte de réflectivité radar (en dBZ) utilisant la projection stéréographique polaire officielle de Météo-France.

### Guide d'installation et d'utilisation

# Prérequis
- Python 3.8+
- Rust et Cargo installés (pour compiler le décodeur ultra-rapide).

# Étape 1 : Préparer l'environnement Python
Il est fortement recommandé d'utiliser un environnement virtuel pour isoler les dépendances du projet.

# Création de l'environnement virtuel :
python -m venv venv

# Activation de l'environnement :
- Sur Windows :
venv\Scripts\activate
- Sur Linux / macOS :
source venv/bin/activate

# Installation des dépendances Python :
pip install -r requirements.txt

# À la racine du projet (là où se trouve le Cargo.toml) :
maturin develop --release

# Le téléchargement nécessite un Token API Météo-France.
# Créez un fichier nommé .env à la racine du projet.
# Ajoutez-y votre token sous ce format :
METEO_TOKEN=votre_token_api_ici_sans_guillemets

# Une fois l'environnement activé, le module Rust compilé et le token configuré, lancez le script principal :
python main.py

### Architecture des résultats
Après exécution, le script génère un dossier data_radar/ structuré ainsi :
- data_radar/grids/ : Les matrices brutes au format compressé .npz.
- data_radar/hdf5/ : Les données d'archivage au format .h5.
- data_radar/plots/ : Les images .png générées affichant la carte radar.

### Axes d'amélioration (Roadmap)
Le projet est en évolution continue. Les prochaines étapes de développement prévues sont :
- Gestion par station : Remplacer l'approche par mosaïque nationale par le traitement des radars individuels (par station) pour une meilleure granularité.
- Lecture intégrale BUFR : Développer le parseur Rust pour lire l'intégralité du standard BUFR (sections 1 à 5) au lieu d'une extraction experte de la grille cible.
- Généralisation : Ouvrir le décodeur à d'autres types de données météorologiques au-delà des radars.
- Automatisation : Mise en place d'un cron job pour automatiser la récupération de la donnée en continu.
- Web & Temps Réel : Création d'un serveur web léger pour distribuer ces données et afficher une animation radar fluide et en temps réel sur une interface client.



### ||| ENGLISH VERSION ||| ###


### Météo-France Radar Pipeline (Python & Rust)
This project orchestrates the downloading, ultra-fast decoding (via Rust), and cartographic visualization of radar data in BUFR format provided by the public Météo-France API.

### Purpose and Performance
The main objective of this project was to overcome the performance limitations associated with decoding complex binary meteorological files (BUFR) in pure Python.

Integrating a native decoding module in Rust yielded massive performance gains:

Decoding time for a mosaic in pure Python: ~46 seconds on average.

Decoding time with the Rust module (PyO3): ~2.3 seconds on average.

Raw data processing is now nearly instantaneous. PNG map generation (via Matplotlib/Cartopy) remains the most time-consuming step of the current pipeline, but the data extraction itself is optimized for real-time.

### How it works
The pipeline is divided into 4 main modules:
- Downloader (downloader.py): Queries the Météo-France API, downloads the latest compressed radar mosaic (.bufr.gz), and decompresses it. It also handles caching to prevent redundant downloads.
- Decoder (Rust / lib.rs): A native module coded in Rust (using PyO3) that scans the binary file at high speed to find the radar grid signature, extract the dynamic reference, and decode millions of pixels.
- Processor (processor.py): Bridges the gap between the raw data decoded by Rust and Python. It structures the data as NumPy arrays and saves them in .npz and .h5 (HDF5) formats for archiving.
- Visualizer (visualizer.py): Generates a radar reflectivity map (in dBZ) using the official Météo-France polar stereographic projection.

### Installation and Usage Guide

# Prerequisites
- Python 3.8+
- Rust and Cargo installed (to compile the ultra-fast decoder).

# Step 1: Prepare the Python environment
It is highly recommended to use a virtual environment to isolate the project's dependencies.

# Create the virtual environment:
python -m venv venv

# Activate the environment:
- On Windows:
venv\Scripts\activate
- On Linux / macOS:
source venv/bin/activate

# Install Python dependencies:
pip install -r requirements.txt

# At the root of the project (where Cargo.toml is located):
maturin develop --release

# Downloading requires a Météo-France API Token.
# Create a file named .env at the root of the project.
# Add your token in this format:
METEO_TOKEN=your_api_token_here_without_quotes

# Once the environment is activated, the Rust module compiled, and the token configured, run the main script:
python main.py

### Output Architecture
After execution, the script generates a data_radar/ folder structured as follows:
- data_radar/grids/: Raw matrices in compressed .npz format.
- data_radar/hdf5/: Archival data in .h5 format.
- data_radar/plots/: Generated .png images displaying the radar map.

### Areas for Improvement (Roadmap)
The project is continuously evolving. The next planned development steps are:
- Station-based management: Replace the national mosaic approach with individual radar processing (by station) for better granularity.
- Full BUFR reading: Develop the Rust parser to read the entire BUFR standard (sections 1 to 5) instead of an expert extraction of the target grid.
- Generalization: Open the decoder to other types of meteorological data beyond radars.
- Automation: Set up a cron job to automate continuous data retrieval.
- Web & Real-Time: Create a lightweight web server to distribute this data and display a smooth, real-time radar animation on a client interface.
