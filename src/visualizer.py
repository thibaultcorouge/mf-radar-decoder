import matplotlib.pyplot as plt
import numpy as np
from pathlib import Path
from datetime import datetime
import cartopy.crs as ccrs
import cartopy.feature as cfeature

class RadarVisualizer:
    """Generates visualizations from processed radar data."""
    
    def __init__(self, output_dir='data_radar/plots'):
        self.output_dir = Path(output_dir)
        self.output_dir.mkdir(exist_ok=True, parents=True)

    def plot_reflectivity(self, data, filename=None):
        """Plots the radar reflectivity on a map."""
        grid = data['grids'].get('reflectivity')
        meta = data['metadata']

        # --- PROJECTIONS ---
        latlon_proj = ccrs.PlateCarree() 
        
        # 1. OFFICIAL PROJECTION (Polar Stereographic, WGS84)
        # true_scale_latitude=60.0 is the European standard for weather radars
        proj_mf = ccrs.Stereographic(
            central_latitude=90.0, 
            central_longitude=0.0, 
            true_scale_latitude=60.0,
            globe=ccrs.Globe(datum='WGS84', ellipse='WGS84')
        )
        
        # Create the map using the defined projection
        ax = plt.axes(projection=proj_mf)
        
        # --- ADDING GEOGRAPHICAL FEATURES ---
        ax.add_feature(cfeature.COASTLINE, linewidth=0.6, zorder=4)
        ax.add_feature(cfeature.BORDERS, linewidth=0.6, zorder=4)
        
        # Adding French Regions (Cartopy native 'admin_1'). 
        # Note: True French departments ('admin_2') require downloading an external shapefile.
        regions = cfeature.NaturalEarthFeature(
            category='cultural',
            name='admin_1_states_provinces_lines',
            scale='10m',
            facecolor='none'
        )
        ax.add_feature(regions, edgecolor='gray', linewidth=0.4, linestyle=':', zorder=4)

        ax.add_feature(cfeature.OCEAN, color='lightblue', alpha=0.3, zorder=1)
        ax.add_feature(cfeature.LAND, color='whitesmoke', zorder=1)
        
        # --- MILLIMETRIC GEOGRAPHICAL CALIBRATION ---
        # Adjust the center of the image here:
        offset_lon = -0.60  
        offset_lat = 0.60   
        
        # Approximate geographical center of Metropolitan France for the radar
        center_lon = 2.5 + offset_lon
        center_lat = 46.4 + offset_lat
          
        # 2. Convert this center to METERS in the stereographic projection
        x_center, y_center = proj_mf.transform_point(center_lon, center_lat, latlon_proj)
        
        # 3. SCALE FACTOR
        # Decrease to shrink the data extent (e.g., 0.93)
        # Increase to expand the data extent (e.g., 1.05)
        scale_factor = 1.08
        
        # Calculate the actual size of the bounding box (1536 km * scale factor)
        image_size_m = (1536 * 1000) * scale_factor
        half_side = image_size_m / 2.0
        
        # Define the properly sized and centered bounding box
        extent_stereo = [
            x_center - half_side,
            x_center + half_side,
            y_center - half_side,
            y_center + half_side
        ]
        
        # 4. Display the image (in Stereographic projection)
        im = ax.imshow(
            grid[::-1, :], 
            cmap='jet', 
            vmin=-10, vmax=70, 
            origin='lower',  
            extent=extent_stereo, 
            transform=proj_mf, 
            alpha=0.6,    # 0.6 transparency to keep coastlines visible underneath
            zorder=3
        )
        
        # 5. CAMERA ZOOM - Kept in Lat/Lon coordinates for simplicity
        extent_zoom = [-5.5, 9.5, 41.0, 51.5] 
        ax.set_extent(extent_zoom, crs=latlon_proj)
        
        obs_time = meta.get('timestamp', '')

        try:
            dt = datetime.strptime(obs_time, "%Y%m%d%H%M%S")
            title_time = dt.strftime("%d/%m/%Y %H:%M UTC")
        except ValueError:
            title_time = obs_time
        
        plt.title(f"Radar Reflectivity - {title_time}", fontsize=14, fontweight='bold')
        plt.colorbar(im, label='dBZ', shrink=0.7)
        
        out_path = self.output_dir / (filename or f"viz_{datetime.now().strftime('%H%M%S')}.png")
        plt.savefig(out_path, dpi=150, bbox_inches='tight')
        plt.close()
        
        print(f" Visualization successfully saved: {out_path}")
        return out_path
