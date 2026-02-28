import os
import re
import gzip
import shutil
from datetime import datetime
from pathlib import Path

import requests
from dotenv import load_dotenv
from tqdm import tqdm

load_dotenv()

class RadarDownloader:
    """Manages the downloading of radar data from the Meteo-France API."""
    
    BASE_URL = "https://public-api.meteofrance.fr/public/DPRadar/v1"
    
    def __init__(self, token=None, input_dir="input_files"):
        self.token = token or os.getenv("METEO_TOKEN")
        if not self.token:
            raise ValueError("Le token API METEO_TOKEN est manquant (vérifiez votre fichier .env)")
            
        self.headers = {
            "apikey": self.token,
            "accept": "*/*"
        }
        
        self.input_dir = Path(input_dir)
        self.input_dir.mkdir(exist_ok=True, parents=True)

    def extract_filename_from_headers(self, response, default_prefix="radar"):
        """Attempts to extract the actual filename from the Meteo-France HTTP headers."""
        cd = response.headers.get('content-disposition')
        if cd:
            # Use a regular expression (Regex) to find what follows 'filename='
            match = re.search(r'filename="?([^"]+)"?', cd)
            if match:
                return match.group(1)
        
        # If there is no header (very rare), create a fallback name
        timestamp = datetime.now().strftime("%Y%m%d_%H%M%S")
        return f"{default_prefix}_{timestamp}.bufr.gz"

    def download_mosaic(self, zone="METROPOLE", product="REFLECTIVITE", resolution="1000"):
        """
        Smartly downloads a radar mosaic, handling caching and extraction.
        """
        endpoint = f"{self.BASE_URL}/mosaiques/{zone}/observations/{product}/produit?maille={resolution}"
        
        print(f" Connexion API : {product} ({zone}, {resolution}m)...")
        try:
            # Connect to the API (using stream=True to read only the headers first)
            response = requests.get(endpoint, headers=self.headers, stream=True, timeout=30)
            response.raise_for_status()
            
            # 1. RETRIEVE THE ACTUAL FILENAME (e.g., T_IMFR27_C_LFPW_20260227150500.bufr.gz)
            original_gz_name = self.extract_filename_from_headers(response)
            
            # Deduce the final uncompressed name (by just removing '.gz')
            bufr_name = original_gz_name[:-3] if original_gz_name.endswith('.gz') else original_gz_name
            bufr_path = self.input_dir / bufr_name
            gz_path = self.input_dir / original_gz_name
            
            # 2. VERIFICATION: DOES THE FILE ALREADY EXIST?
            if bufr_path.exists():
                print(f" Le fichier {bufr_name} est déjà présent en cache. Téléchargement ignoré.")
                # Close the connection cleanly since we are not downloading
                response.close() 
                return bufr_path
                
            # 3. DOWNLOADING
            total_size_in_bytes = int(response.headers.get('content-length', 0))
            block_size = 8192  # 8 KB
            
            with tqdm(total=total_size_in_bytes, unit='iB', unit_scale=True, desc=f" {original_gz_name}") as progress_bar:
                with open(gz_path, "wb") as f:
                    for chunk in response.iter_content(chunk_size=block_size):
                        progress_bar.update(len(chunk))
                        f.write(chunk)
            
            print(f" Archive reçue. Décompression en cours...")
            
            # 4. DECOMPRESSION
            with gzip.open(gz_path, 'rb') as f_in:
                with open(bufr_path, 'wb') as f_out:
                    shutil.copyfileobj(f_in, f_out)
            
            # 5. CLEANUP
            gz_path.unlink()
            
            print(f" Fichier prêt : {bufr_path}")
            return bufr_path
            
        except requests.exceptions.HTTPError as e:
            print(f" Erreur HTTP (Vérifiez votre token ou les quotas) : {e}")
            return None
        except Exception as e:
            print(f" Erreur lors du téléchargement : {e}")
            return None
