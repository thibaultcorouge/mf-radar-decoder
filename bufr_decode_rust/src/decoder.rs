// use pyo3::prelude::*;
// use crate::bit_reader::extract_bits;
// use std::fs;

// #[pyfunction]
// pub fn decodage_expert_radar(chemin_fichier: String) -> PyResult<(Vec<f64>, usize, f64)> {
//     let donnees = fs::read(&chemin_fichier)
//         .map_err(|e| pyo3::exceptions::PyIOError::new_err(format!("Erreur: {}", e)))?;
    
//     // Le nombre magique de pixels (1536 * 1536)
//     let cible: u64 = 2359296; 
//     let mut offset_grille_3 = 0;
//     let max_bits = donnees.len() * 8;

//     // 1. RECHERCHE DE LA SIGNATURE (Scanner 77 millions de bits à la vitesse de l'éclair)
//     let mut window: u64 = 0;
//     for i in 1232..(1232 + 31) {
//         let byte_idx = i / 8;
//         let bit_idx = 7 - (i % 8);
//         let bit = (donnees[byte_idx] >> bit_idx) & 1;
//         window = (window << 1) | (bit as u64);
//     }
    
//     for i in (1232 + 31)..max_bits {
//         let byte_idx = i / 8;
//         let bit_idx = 7 - (i % 8);
//         let bit = (donnees[byte_idx] >> bit_idx) & 1;
//         window = ((window << 1) | (bit as u64)) & 0xFFFFFFFF;
        
//         // Si on trouve le nombre de répétitions (2359296)
//         if window == cible {
//             let match_end = i + 1;
//             // On sait que la Grille 3 (Réflectivité) est vers la fin (après 40 millions de bits)
//             if match_end > 40_000_000 {
//                 offset_grille_3 = match_end;
//                 break;
//             }
//         }
//     }
    
//     if offset_grille_3 == 0 {
//         return Err(pyo3::exceptions::PyValueError::new_err("Signature de la Grille introuvable !"));
//     }
    
//     // 2. EXTRACTION DE LA RÉFÉRENCE DYNAMIQUE (Les 11 bits juste avant la signature)
//     let start_new_ref = offset_grille_3 - 43; // 32 bits de cible + 11 bits de ref
//     let raw_ref = extract_bits(&donnees, start_new_ref, 11);
    
//     // Décodage du signe selon la norme BUFR (Le premier bit indique si c'est négatif)
//     let is_negative = (raw_ref >> 10) == 1;
//     let abs_val = raw_ref & 0x3FF;
//     let reference = if is_negative {
//         -(abs_val as f64)
//     } else {
//         abs_val as f64
//     };
    
//     // 3. DÉCODAGE DE L'IMAGE
//     let largeur_pixel = 11;
//     let nb_pixels = 2359296;
//     let scale = 1.0;
//     let mut pixels = Vec::with_capacity(nb_pixels);
    
//     let mut bit_cursor = offset_grille_3;
//     let valeur_manquante = (1_u64 << largeur_pixel) - 1; // 2047 en 11 bits
    
//     for _ in 0..nb_pixels {
//         if bit_cursor + largeur_pixel > max_bits { break; }
        
//         let valeur_brute = extract_bits(&donnees, bit_cursor, largeur_pixel);
//         bit_cursor += largeur_pixel;
        
//         if valeur_brute == valeur_manquante {
//             pixels.push(f64::NAN);
//         } else {
//             let vraie_valeur = (valeur_brute as f64 + reference) / 10_f64.powf(scale);
//             pixels.push(vraie_valeur);
//         }
//     }
    
//     // On renvoie un Tuple : (Image, Offset Trouvé, Référence Dynamique)
//     Ok((pixels, offset_grille_3, reference))
// }

use pyo3::prelude::*;
use crate::bit_reader::extract_bits;
use std::fs;

/// Expert decoder for Meteo-France radar BUFR files.
///
/// Scans the binary file to find the specific data grid signature,
/// extracts the dynamic reference, and decodes the radar reflectivity image.
///
/// # Arguments
///
/// * `chemin_fichier` - The path to the BUFR file.
///
/// # Returns
///
/// A PyResult containing a tuple:
/// * `Vec<f64>` - The decoded image pixels.
/// * `usize` - The bit offset where the grid data was found.
/// * `f64` - The extracted dynamic reference value.
#[pyfunction]
pub fn decodage_expert_radar(chemin_fichier: String) -> PyResult<(Vec<f64>, usize, f64)> {
    let donnees = fs::read(&chemin_fichier)
        .map_err(|e| pyo3::exceptions::PyIOError::new_err(format!("Erreur de lecture : {}", e)))?;
    
    // The magic number of pixels for the radar grid (1536 * 1536)
    let cible: u64 = 2359296; 
    let mut offset_grille_3 = 0;
    let max_bits = donnees.len() * 8;

    // 1. SIGNATURE SEARCH (Scanning bits lightning-fast)
    let mut window: u64 = 0;
    
    // Initialize the sliding window with the first 31 bits
    for i in 1232..(1232 + 31) {
        let byte_idx = i / 8;
        let bit_idx = 7 - (i % 8);
        let bit = (donnees[byte_idx] >> bit_idx) & 1;
        window = (window << 1) | (bit as u64);
    }
    
    // Slide the window across the rest of the file
    for i in (1232 + 31)..max_bits {
        let byte_idx = i / 8;
        let bit_idx = 7 - (i % 8);
        let bit = (donnees[byte_idx] >> bit_idx) & 1;
        
        // Keep only the last 32 bits
        window = ((window << 1) | (bit as u64)) & 0xFFFFFFFF;
        
        // If we find the exact number of repetitions (2,359,296)
        if window == cible {
            let match_end = i + 1;
            // We know Grid 3 (Reflectivity) is located later in the file (after 40 million bits)
            if match_end > 40_000_000 {
                offset_grille_3 = match_end;
                break;
            }
        }
    }
    
    if offset_grille_3 == 0 {
        return Err(pyo3::exceptions::PyValueError::new_err("Signature de la Grille introuvable !"));
    }
    
    // 2. DYNAMIC REFERENCE EXTRACTION (11 bits right before the signature)
    // 32 bits for the target signature + 11 bits for the reference = 43 bits
    let start_new_ref = offset_grille_3 - 43; 
    let raw_ref = extract_bits(&donnees, start_new_ref, 11);
    
    // Sign decoding according to the BUFR standard (the first bit indicates if it is negative)
    let is_negative = (raw_ref >> 10) == 1;
    let abs_val = raw_ref & 0x3FF; // Mask to keep the 10 remaining bits
    
    let reference = if is_negative {
        -(abs_val as f64)
    } else {
        abs_val as f64
    };
    
    // 3. IMAGE DECODING
    let largeur_pixel = 11;
    let nb_pixels = 2359296;
    let scale = 1.0;
    let mut pixels = Vec::with_capacity(nb_pixels);
    
    let mut bit_cursor = offset_grille_3;
    
    // In BUFR, if all bits are 1, it represents a missing value (NaN).
    // For 11 bits: 2^11 - 1 = 2047
    let valeur_manquante = (1_u64 << largeur_pixel) - 1; 
    
    for _ in 0..nb_pixels {
        if bit_cursor + largeur_pixel > max_bits { 
            break; // Safety check to prevent out-of-bounds reading
        }
        
        let valeur_brute = extract_bits(&donnees, bit_cursor, largeur_pixel);
        bit_cursor += largeur_pixel;
        
        if valeur_brute == valeur_manquante {
            pixels.push(f64::NAN);
        } else {
            // Standard BUFR formula: Value = (Raw + Reference) / 10^Scale
            let vraie_valeur = (valeur_brute as f64 + reference) / 10_f64.powf(scale);
            pixels.push(vraie_valeur);
        }
    }
    
    // Return a Tuple: (Image Vector, Found Offset, Dynamic Reference)
    Ok((pixels, offset_grille_3, reference))
}
