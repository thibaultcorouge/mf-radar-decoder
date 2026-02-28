#!/usr/bin/env python
# coding: utf-8
"""
MAIN OPERATOR - Meteo France Radar
This script orchestrates the downloading, decoding, and visualization of radar data.
"""
import time
from src.downloader import RadarDownloader
from src.processor import RadarProcessor
from src.visualizer import RadarVisualizer
from pathlib import Path

def run_pipeline():
    # 1. Pipeline configuration
    DATA_DIR = "data_radar"
    
    downloader = RadarDownloader()
    processor = RadarProcessor(output_dir=DATA_DIR)
    visualizer = RadarVisualizer(output_dir=f"{DATA_DIR}/plots")
    
    print(" Démarrage du pipeline radar...")

    # 2. Data download
    bufr_file = downloader.download_mosaic()
    
    if not bufr_file or not bufr_file.exists():
        print(" Échec du téléchargement. Arrêt.")
        return

    # 3. Data processing (Decoding and NPZ/HDF5 storage)
    try:
        start = time.time()
        data, saved_paths = processor.process(bufr_file)
        print(f" Données traitées. Stockées en : {saved_paths['npz']}")
        end = time.time()
        print(f" Durée du décodage : {end - start:.4f} seconds")
    except Exception as e:
        print(f" Erreur lors du traitement : {e}")
        return

    # 4. Data visualization
    print(" Génération des cartes...")

    obs_time = data['metadata'].get('timestamp', 'unknown_time')
    plot_filename = f"radar_ref_{obs_time}.png"
    
    visualizer.plot_reflectivity(data, filename=plot_filename)
    
    print("\n Terminé ! Consultez le dossier 'data_radar' pour les résultats.")

if __name__ == "__main__":
    run_pipeline()
