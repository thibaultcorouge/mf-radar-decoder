import re
import numpy as np
import h5py
from datetime import datetime
from pathlib import Path

import bufr_decode_rust

class RadarProcessor:
    """Decodes BUFR files and manages data storage (NPZ/HDF5 formats)."""

    def __init__(self, output_dir='data_radar'):
        self.output_dir = Path(output_dir)
        self.output_dir.mkdir(exist_ok=True, parents=True)
        (self.output_dir / 'grids').mkdir(exist_ok=True)
        (self.output_dir / 'hdf5').mkdir(exist_ok=True)

    def process(self, bufr_path):
        """Executes the complete data processing pipeline."""
        bufr_path = Path(bufr_path)
        if not bufr_path.exists():
            raise FileNotFoundError(f"Fichier BUFR introuvable : {bufr_path}")

        print(f" Decodage Rust en cours pour {bufr_path.name}... ")

        match = re.search(r'_(\d{12,14})', bufr_path.name)
        if match:
            timestamp = match.group(1)
        else:
            timestamp = datetime.now().strftime("%Y%m%d%H%M%S")

        side_length = 1536
        nb_pixels = side_length * side_length  # 2,359,296 pixels

        # 1. EXPERT RUST DECODING (Automatic search)
        pixels, offset_found, ref_found = bufr_decode_rust.decodage_expert_radar(str(bufr_path))
        
        print(f" ALIGNEMENT PARFAIT : Offset trouvé au bit {offset_found}")
        print(f" RÉFÉRENCE LUE : {ref_found} dBZ (Fini la surestimation !)")
        
        # Fill missing pixels with NaN if necessary
        if len(pixels) < nb_pixels:
            pixels.extend([np.nan] * (nb_pixels - len(pixels)))
        
        # 2. CONVERSION TO NUMPY ARRAY
        grid_reflectivity = np.array(pixels).reshape((side_length, side_length))

        # 3. METADATA AND DATA STRUCTURE
        data = {
            'grids': {
                'reflectivity': grid_reflectivity
            },
            'metadata': {
                'source': bufr_path.name,
                'timestamp': timestamp,  # Extracted via regex above
                'shape': (side_length, side_length),
                'offset': offset_found,
                'reference': ref_found
            }
        }
        
        # 4. DATA SAVING
        # Use the extracted timestamp to name the output files
        saved_paths = self.save_all(data, timestamp)
        
        return data, saved_paths        

    def save_all(self, data, timestamp):
        """Saves data in NPZ (for speed) and HDF5 (for clean archiving) formats."""
        saved_paths = {}
        
        # NPZ Save
        npz_path = self.output_dir / 'grids' / f"radar_{timestamp}.npz"
        np.savez_compressed(npz_path, **data['grids'], metadata=data['metadata'])
        saved_paths['npz'] = npz_path
        
        # HDF5 Save (Optional but recommended for professional archiving)
        h5_path = self.output_dir / 'hdf5' / f"radar_{timestamp}.h5"
        with h5py.File(h5_path, 'w') as f:
            for name, grid in data['grids'].items():
                grid_clean = np.nan_to_num(grid, nan=-99.0)
                f.create_dataset(name, data=grid_clean, compression="gzip")
            
            # Save metadata as HDF5 attributes
            for k, v in data['metadata'].items():
                f.attrs[k] = str(v)
                
        saved_paths['hdf5'] = h5_path
                    
        return saved_paths
