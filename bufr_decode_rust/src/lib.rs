// use pyo3::prelude::*;
// use std::collections::HashMap;
// use std::fs;

// //--- STRUCTURE DE DONNEES ---

// //Représente une entrée de la Table B du format BUFR


// mod bit_reader;
// mod decoder;

// use decoder::decodage_expert_radar;

// // #[derive(Debug, Clone)]
// // struct TableBEntry {
// //     f: u8,
// //     x: u8,
// //     y: u8,
// //     name: String,
// //     unit: String,
// //     scale: i32,
// //     reference: i32,
// //     width: u32,
// // }

// // // --- FONCTIONS INTERNES RUST ---


// // //Fonction pour charger la table B en mémoire depuis le CSV embarqué
// // fn load_table_b() -> HashMap<(u8, u8, u8), TableBEntry> {
// //     // include_str! embarque le texte du CSV directement dans le code binaire compilé !
// //     let csv_content = include_str!("../data/bufrtabb_11.csv");

// //     let mut map = HashMap::new();

// //     // On lit le CSV (le délimiteur est ici un point virgule dans les tables csv)
// //     let mut rdr = csv::ReaderBuilder::new()
// //         .delimiter(b';')
// //         .has_headers(false) // True si la première ligne est un en-tête
// //         .from_reader(csv_content.as_bytes());
 
// //     for result in rdr.records() {
// //         if let Ok(record) =result {
// //             //gestion d'erreur
// //             if record.len() >= 8 {
// //                 let f: u8 = record[0].parse().unwrap_or(0);
// //                 let x: u8 = record[1].parse().unwrap_or(0);
// //                 let y: u8 = record[2].parse().unwrap_or(0);

// //                 let entry = TableBEntry {
// //                     f,
// //                     x,
// //                     y,
// //                     name: record[3].to_string(),
// //                     unit: record[4].to_string(),
// //                     scale: record[5].parse().unwrap_or(0),
// //                     reference: record[6].parse().unwrap_or(0),
// //                     width: record[7].parse().unwrap_or(0),
// //                 };

// //                 // on stock l'entrée dans le dictionnaire avec la clé (F, X, Y)
// //                 map.insert((f, x, y), entry);
// //             }
// //         }
// //     }
// //     map
// // }

// // // --- INTERFACE PYTHON ---


// // #[pyfunction]
// // fn check_tables() -> PyResult<String> {
// //     // on charge la table b
// //     let table_b = load_table_b();

// //     // on check combien d'éléments on à chargés
// //     let count = table_b.len();

// //     // On essaie de récupérer un descripteur précis pour l'exemple (ex: F=0, X=1, Y=1)
// //     let exemple = if let Some(entry) = table_b.get(&(0, 1, 1)) {
// //         format!("Le descripteur 0-01-001 est : {} (Largeur : {} bits)", entry.name, entry.width)
// //     } else {
// //         "Descripteur 0-01-001 non trouvé".to_string()
// //     };

// //     Ok(format!("TableB chargé avec succés ! {} entrées trouvées; \n{}", count, exemple))
// // }


// // // --- Lecture de Bits ---

// // // struct pour lire un tableau d'octets, bit à bit
// // struct BitReader<'a> {
// //     data: &'a [u8], // réference vers le tableau d'octet
// //     bit_offset: usize, //position actuelle en bits
// // }

// // impl<'a> BitReader<'a> {
// //     //crée un nouveau lecteur
// //     fn new(data: &'a [u8]) -> Self {
// //         BitReader { data, bit_offset: 0 }
// //     }

// //     /// Lit un fichier défini de bits et renvoie un entier (u64)
// //     fn read_bits(&mut self, nb_bits: usize) -> u64 {
// //         if nb_bits == 0 { return 0; }

// //         let mut result: u64 = 0;
// //         for _ in 0..nb_bits {
// //             let byte_idx = self.bit_offset / 8; // Trouve dans quel octet on est
// //             let bit_idx = 7 - (self.bit_offset % 8); // Trouve quel bit lire (gauche à droite)

// //             //Extraction du bit avec des opérations binaires
// //             let bit = (self.data[byte_idx] >> bit_idx) & 1;

// //             // on ajoute le bit à notre résultat
// //             result = (result << 1) | (bit as u64);

// //             self.bit_offset += 1; //on avance d'1 bit 
// //         }
// //         result
// //     }
// // }

// // // --- TRADUCTION DES FONCTIONS METIER ---

// // //fonction de reflectivité

// // fn decode_reflectivite(pixel: u64, bruit: f64) -> f64 {
// //     match pixel {
// //         0 => bruit,
// //         1 => bruit + 3.0,
// //         2 => -9.0,
// //         3..=79 =>(pixel as f64) - 11.0,
// //         255 => f64::NAN, //Not a Number
// //         _ => f64::NAN,
// //     }
// // }

// // // Nouvelle fonction python pour tester

// // #[pyfunction]
// // fn test_decode_bits() -> PyResult<String> {
// //     //imaginons un test avec 2 octets d'un fichier binaire
// //     // 0b10001011, 0b01000000 ( en décimal : 139 et 64)
// //     let fausses_donnees: [u8; 2] = [0b10001011, 0b01000000];

// //     // on initialise le lecteur
// //     let mut lecteur = BitReader::new(&fausses_donnees);
// //     // on lit les 4 premiers bits (devrait être 1000 soit 8 en décimal)
// //     let valeur1 = lecteur.read_bits(4);

// //     //on lit les 8 bits suivants (devrait être 10110100, soit 180 en décimal)
// //     // on lit à cheval entre le premier et le deuxième octet
// //     let valeur2 = lecteur.read_bits(8);

// //     // on test la fonction avec une valeur lue (exemple: pixel = 70, bruit=-30.0)
// //     let pixel = 70;
// //     let ref_z = decode_reflectivite(pixel, -30.0);

// //     Ok(format!(
// //         "Test de lecture binaire :\nValeur 4 bits: {}\nValeur 8bits : {}\nTest reflZ(70): {}dBZ",
// //         valeur1, valeur2, ref_z
// //     ))
// // }

// // #[pyfunction]
// // fn lire_en_tete_bufr(chemin_fichier: String) -> PyResult<String> {
// //     // fs::read charge tout le fichier binaire en mémoire sous forme de Vec<u8> (vecteur d'octets)
// //     let donnees = match fs::read(&chemin_fichier) {
// //         Ok(bytes) => bytes,
// //         Err(e) => return Ok(format!("Erreur lors de la lecture du fichier : {}", e)),
// //     };

// //     // Un fichier BUFR fait au minimum 8 octets
// //     if donnees.len() < 8 {
// //         return Ok("Fichier trop court pour être un BUFR.".to_string());
// //     }

// //     // SECTION 0 : Les 4 premiers octets doivent former le mot "BUFR"
// //     let magic = &donnees[0..4];
// //     let magic_str = std::str::from_utf8(magic).unwrap_or("????");
    
// //     if magic_str != "BUFR" {
// //         return Ok(format!(
// //             "Ce n'est pas un fichier BUFR standard. En-tête trouvé : {}", magic_str
// //         ));
// //     }

// //     // SECTION 0 : La longueur totale du message est codée sur 3 octets (24 bits) aux index 4, 5 et 6.
// //     // On utilise les opérateurs de décalage de bits (<<) pour recombiner ces 3 octets en un seul nombre.
// //     let longueur_message = ((donnees[4] as usize) << 16) | 
// //                            ((donnees[5] as usize) << 8) | 
// //                            (donnees[6] as usize);

// //     // SECTION 0 : Le numéro d'édition du BUFR (index 7)
// //     let edition = donnees[7];

// //     Ok(format!(
// //         "Fichier lu avec succès : {}\nTaille totale sur le disque : {} octets\n--- SECTION 0 ---\nMot magique : {}\nLongueur du message BUFR : {}\nÉdition : {}",
// //         chemin_fichier, donnees.len(), magic_str, longueur_message, edition
// //     ))
// // }


// // #[pyfunction]
// // fn explorer_sections_bufr(chemin_fichier: String) -> PyResult<String> {
// //     let donnees = match fs::read(&chemin_fichier) {
// //         Ok(bytes) => bytes,
// //         Err(e) => return Ok(format!("Erreur lors de la lecture : {}", e)),
// //     };

// //     if donnees.len() < 8 {
// //         return Ok("Fichier trop court.".to_string());
// //     }

// //     let mut rapport = format!("--- Exploration de {} ---\n", chemin_fichier);
    
// //     // On commence juste après la Section 0 (donc à l'octet 8)
// //     let mut offset = 8; 
// //     let mut num_section_attendue = 1;

// //     // On boucle tant qu'on n'a pas atteint la fin du fichier
// //     while offset < donnees.len() {
// //         // Est-ce qu'on est arrivés à la Section 5 (Fin du message) ?
// //         if offset + 4 <= donnees.len() {
// //             let magic = std::str::from_utf8(&donnees[offset..offset+4]).unwrap_or("????");
// //             if magic == "7777" {
// //                 rapport.push_str(&format!("[Offset {}] Section 5 : 7777 (Fin parfaite du fichier)\n", offset));
// //                 break;
// //             }
// //         }

// //         // On lit la longueur de la section sur 3 octets (24 bits)
// //         let longueur_section = ((donnees[offset] as usize) << 16) | 
// //                                ((donnees[offset+1] as usize) << 8) | 
// //                                (donnees[offset+2] as usize);

// //         // Dans la norme BUFR, le numéro de la section est généralement sur le 4ème octet,
// //         // SAUF pour la section 1 où c'est implicite.
// //         let numero_section = if num_section_attendue == 1 {
// //             1
// //         } else {
// //             donnees[offset+3]
// //         };

// //         rapport.push_str(&format!(
// //             "[Offset {}] Section {} trouvée -> Longueur : {} octets\n", 
// //             offset, numero_section, longueur_section
// //         ));

// //         // On avance notre "curseur" de la longueur de la section pour atterrir sur la suivante !
// //         offset += longueur_section;
// //         num_section_attendue += 1; // On s'attend à lire la section suivante après
// //     }

// //     Ok(rapport)
// // }


// // // --- LECTURE DE LA SECTION 3 (DESCRIPTEURS) ---

// // #[pyfunction]
// // fn lire_section_3(chemin_fichier: String) -> PyResult<String> {
// //     let donnees = match std::fs::read(&chemin_fichier) {
// //         Ok(bytes) => bytes,
// //         Err(e) => return Ok(format!("Erreur lors de la lecture : {}", e)),
// //     };

// //     // D'après ton exploration, on sait que la Section 3 commence à l'octet 30
// //     let offset_sec3 = 30;
    
// //     // Les 3 premiers octets donnent la longueur
// //     let longueur = ((donnees[offset_sec3] as usize) << 16) | 
// //                    ((donnees[offset_sec3+1] as usize) << 8) | 
// //                    (donnees[offset_sec3+2] as usize);
                   
// //     // Les octets 4 et 5 (index relatifs) contiennent le nombre de sous-ensembles (ex: nombre de pixels)
// //     let nb_subsets = ((donnees[offset_sec3+4] as usize) << 8) | (donnees[offset_sec3+5] as usize);
    
// //     // L'octet 6 est un flag (données observées ou non, compressées ou non)
// //     let flag_compression = donnees[offset_sec3+6];
// //     let est_compresse = (flag_compression & 0b01000000) != 0; // On vérifie le bit de compression

// //     let mut rapport = format!(
// //         "--- SECTION 3 ---\nLongueur : {} octets\nNombre de sous-ensembles : {}\nDonnées compressées : {}\n\nDescripteurs trouvés :\n", 
// //         longueur, nb_subsets, est_compresse
// //     );
    
// //     // Les descripteurs commencent à l'octet 7 de la section 3
// //     let debut_descripteurs = offset_sec3 + 7;
// //     let fin_descripteurs = offset_sec3 + longueur;
    
// //     let mut i = debut_descripteurs;
// //     while i < fin_descripteurs {
// //         // On combine 2 octets pour faire un entier de 16 bits
// //         let desc_val = ((donnees[i] as u16) << 8) | (donnees[i+1] as u16);
        
// //         // Extraction avec des masques binaires
// //         let f = (desc_val >> 14) & 0b11;        // Les 2 premiers bits
// //         let x = (desc_val >> 8) & 0b111111;     // Les 6 bits suivants
// //         let y = desc_val & 0b11111111;          // Les 8 derniers bits
        
// //         rapport.push_str(&format!("F={} X={:02} Y={:03}\n", f, x, y));
        
// //         i += 2; // On avance de 2 octets pour le descripteur suivant
// //     }
    
// //     Ok(rapport)
// // }


// // // --- Decoder ---

// // // #[pyfunction]
// // // fn decodage_rapide_radar(chemin_fichier: String) -> PyResult<(Vec<f64>, usize)> {
// // //     let donnees = match std::fs::read(&chemin_fichier) {
// // //         Ok(bytes) => bytes,
// // //         Err(e) => return Err(pyo3::exceptions::PyIOError::new_err(format!("Erreur: {}", e))),
// // //     };

// // //     // après l'exploration on sait que la section 4 commence à l'octet 150
// // //     let offset_sec4 = 150;

// // //     // on check si on est bien situe dans la section 4 (simplifie)
// // //     let longueur_sec4 = ((donnees[offset_sec4] as usize) << 16) |
// // //                         ((donnees[offset_sec4+1] as usize) << 8) |
// // //                         (donnees[offset_sec4+2] as usize);

// // //     // les données commence à l'octet 4 de la section 4
// // //     let debut_donnees = offset_sec4 + 4;

// // //     // BitReader init only on the section 4
// // //     let mut lecteur = BitReader::new(&donnees);
// // //     lecteur.bit_offset = debut_donnees * 8; // converting offset into bits

// // //     // --- PHASE 1 : LECTURE DES MÉTADONNÉES GLOBALES ---
// // //     // (Ici, on lit les premiers descripteurs de ta liste F=0. 
// // //     // Pour l'exemple, on avance le curseur de quelques bits typiques de métadonnées, 
// // //     // mais il faudra l'ajuster selon la somme exacte des Data Width de tes premiers F=0)
    
// // //     // Exemple : Imaginons que les 200 premiers bits contiennent la date, la position du radar, etc.
// // //     // On les "saute" pour l'instant pour atteindre les pixels.
// // //     // Dans la version finale, on lira ces bits un par un.
    
// // //     // --- PHASE 2 : LECTURE DE L'IMAGE ---
// // //     // Supposons qu'on a lu la largeur (width) du pixel dans les opérateurs F=2, 
// // //     // pour la réflectivité radar Météo-France, c'est généralement 8 bits (1 octet) par pixel.
// // //     let largeur_pixel = 8; 
    
// // //     // Supposons qu'on a extrait le nombre de pixels du descripteur de répétition
// // //     // (Pour l'exemple, on calcule le nombre de pixels restants dans la section)
// // //     let bits_restants = (longueur_sec4 - 4) * 8;
// // //     let nb_pixels_estime = bits_restants / largeur_pixel;
    
// // //     // ALLOCATION MÉMOIRE INSTANTANÉE (C'est ça qui rend Rust si rapide)
// // //     let mut pixels: Vec<f64> = Vec::with_capacity(nb_pixels_estime);

// // //     // BOUCLE DE DÉCODAGE ULTRA-RAPIDE
// // //     // (Cette boucle va traiter des millions de pixels en quelques millisecondes)
// // //     for _ in 0..nb_pixels_estime {
// // //         let valeur_brute = lecteur.read_bits(largeur_pixel);
        
// // //         // On applique ta fonction reflZ traduite en Rust
// // //         let reflet_dbz = decode_reflectivite(valeur_brute, -32.0); // Remplacer -32.0 par le vrai "bruiti"
        
// // //         pixels.push(reflet_dbz);
// // //     }

// // //     // On renvoie un Tuple à Python : (Le tableau de pixels, Le nombre de pixels lus)
// // //     Ok((pixels, nb_pixels_estime))
// // // }

// // // #[pyfunction]
// // // fn decodage_rapide_radar(
// // //     chemin_fichier: String, 
// // //     offset_bits: usize, 
// // //     largeur_pixel: usize, 
// // //     nb_pixels: usize
// // // ) -> PyResult<Vec<f64>> {
    
// // //     let donnees = match std::fs::read(&chemin_fichier) {
// // //         Ok(bytes) => bytes,
// // //         Err(e) => return Err(pyo3::exceptions::PyIOError::new_err(format!("Erreur: {}", e))),
// // //     };

// // //     let mut lecteur = BitReader::new(&donnees);
// // //     lecteur.bit_offset = offset_bits;

// // //     let mut pixels: Vec<f64> = Vec::with_capacity(nb_pixels);

// // //     for _ in 0..nb_pixels {
// // //         // Sécurité pour ne pas déborder du fichier
// // //         if lecteur.bit_offset + largeur_pixel > donnees.len() * 8 {
// // //             break;
// // //         }

// // //         let valeur_brute = lecteur.read_bits(largeur_pixel);
        
// // //         // On applique un décodage classique (à ajuster selon tes vraies tables plus tard)
// // //         let reflet_dbz = match valeur_brute {
// // //             0 => -32.0,
// // //             1 => -29.0,
// // //             2 => -9.0,
// // //             255 => f64::NAN, // Valeur manquante si le pixel fait 8 bits
// // //             _ => (valeur_brute as f64) - 11.0,
// // //         };
        
// // //         pixels.push(reflet_dbz);
// // //     }

// // //     Ok(pixels)
// // // }


// // #[pyfunction]
// // fn decodage_rapide_radar(
// //     chemin_fichier: String, 
// //     offset_bits: usize, 
// //     largeur_pixel: usize, 
// //     nb_pixels: usize,
// //     reference: f64,
// //     scale: f64
// // ) -> PyResult<Vec<f64>> {
    
// //     let donnees = match std::fs::read(&chemin_fichier) {
// //         Ok(bytes) => bytes,
// //         Err(e) => return Err(pyo3::exceptions::PyIOError::new_err(format!("Erreur: {}", e))),
// //     };

// //     let mut lecteur = BitReader::new(&donnees);
// //     lecteur.bit_offset = offset_bits;

// //     let mut pixels: Vec<f64> = Vec::with_capacity(nb_pixels);
    
// //     // Dans le format BUFR, si tous les bits d'une donnée valent 1, c'est une donnée manquante (NaN).
// //     // Ex: pour 11 bits, la valeur manquante est 2^11 - 1 = 2047.
// //     let valeur_manquante = (1_u64 << largeur_pixel) - 1;

// //     for _ in 0..nb_pixels {
// //         if lecteur.bit_offset + largeur_pixel > donnees.len() * 8 {
// //             break; // Sécurité fin de fichier
// //         }

// //         let valeur_brute = lecteur.read_bits(largeur_pixel);
        
// //         let vraie_valeur = if valeur_brute == valeur_manquante {
// //             f64::NAN
// //         } else {
// //             // Formule standard BUFR : Valeur = (Brut + Reference) / 10^Scale
// //             (valeur_brute as f64 + reference) / 10_f64.powf(scale)
// //         };
        
// //         pixels.push(vraie_valeur);
// //     }

// //     Ok(pixels)
// // }



// // #[pyfunction]
// // fn decodage_image_radar(
// //     chemin_fichier: String, 
// //     bit_offset_start: usize, 
// //     nb_pixels: usize, 
// //     bruit: f64
// // ) -> PyResult<Vec<f64>> {
    
// //     // On charge le fichier en mémoire
// //     let donnees = match std::fs::read(&chemin_fichier) {
// //         Ok(bytes) => bytes,
// //         Err(e) => return Err(pyo3::exceptions::PyIOError::new_err(format!("Erreur de lecture: {}", e))),
// //     };

// //     // On initialise notre lecteur de bits
// //     let mut lecteur = BitReader::new(&donnees);
    
// //     // MAGIE : On place le curseur EXACTEMENT là où Python nous a dit de commencer !
// //     lecteur.bit_offset = bit_offset_start;

// //     // Allocation de la mémoire pour l'image
// //     let mut pixels: Vec<f64> = Vec::with_capacity(nb_pixels);
// //     let largeur_pixel = 8; // Les pixels radar Météo-France font toujours 8 bits

// //     // La boucle ultra-rapide
// //     for _ in 0..nb_pixels {
// //         // Sécurité : si on déborde du fichier, on arrête proprement
// //         if lecteur.bit_offset + largeur_pixel > donnees.len() * 8 {
// //             break;
// //         }

// //         let valeur_brute = lecteur.read_bits(largeur_pixel);
// //         let reflet_dbz = decode_reflectivite(valeur_brute, bruit);
// //         pixels.push(reflet_dbz);
// //     }

// //     // On renvoie directement la liste à Python !
// //     Ok(pixels)
// // }


// // // Une fonction ultra-rapide pour extraire N bits n'importe où
// // fn extract_bits(data: &[u8], start_bit: usize, n_bits: usize) -> u64 {
// //     if n_bits == 0 { return 0; }
// //     let mut result = 0;
// //     for i in 0..n_bits {
// //         let byte_idx = (start_bit + i) / 8;
// //         let bit_idx = 7 - ((start_bit + i) % 8);
// //         let bit = (data[byte_idx] >> bit_idx) & 1;
// //         result = (result << 1) | (bit as u64);
// //     }
// //     result
// // }

// // #[pyfunction]
// // fn decodage_expert_radar(chemin_fichier: String) -> PyResult<(Vec<f64>, usize, f64)> {
// //     let donnees = fs::read(&chemin_fichier)
// //         .map_err(|e| pyo3::exceptions::PyIOError::new_err(format!("Erreur: {}", e)))?;
    
// //     // Le nombre magique de pixels (1536 * 1536)
// //     let cible: u64 = 2359296; 
// //     let mut offset_grille_3 = 0;
// //     let max_bits = donnees.len() * 8;

// //     // 1. RECHERCHE DE LA SIGNATURE (Scanner 77 millions de bits à la vitesse de l'éclair)
// //     let mut window: u64 = 0;
// //     for i in 1232..(1232 + 31) {
// //         let byte_idx = i / 8;
// //         let bit_idx = 7 - (i % 8);
// //         let bit = (donnees[byte_idx] >> bit_idx) & 1;
// //         window = (window << 1) | (bit as u64);
// //     }
    
// //     for i in (1232 + 31)..max_bits {
// //         let byte_idx = i / 8;
// //         let bit_idx = 7 - (i % 8);
// //         let bit = (donnees[byte_idx] >> bit_idx) & 1;
// //         window = ((window << 1) | (bit as u64)) & 0xFFFFFFFF;
        
// //         // Si on trouve le nombre de répétitions (2359296)
// //         if window == cible {
// //             let match_end = i + 1;
// //             // On sait que la Grille 3 (Réflectivité) est vers la fin (après 40 millions de bits)
// //             if match_end > 40_000_000 {
// //                 offset_grille_3 = match_end;
// //                 break;
// //             }
// //         }
// //     }
    
// //     if offset_grille_3 == 0 {
// //         return Err(pyo3::exceptions::PyValueError::new_err("Signature de la Grille introuvable !"));
// //     }
    
// //     // 2. EXTRACTION DE LA RÉFÉRENCE DYNAMIQUE (Les 11 bits juste avant la signature)
// //     let start_new_ref = offset_grille_3 - 43; // 32 bits de cible + 11 bits de ref
// //     let raw_ref = extract_bits(&donnees, start_new_ref, 11);
    
// //     // Décodage du signe selon la norme BUFR (Le premier bit indique si c'est négatif)
// //     let is_negative = (raw_ref >> 10) == 1;
// //     let abs_val = raw_ref & 0x3FF;
// //     let reference = if is_negative {
// //         -(abs_val as f64)
// //     } else {
// //         abs_val as f64
// //     };
    
// //     // 3. DÉCODAGE DE L'IMAGE
// //     let largeur_pixel = 11;
// //     let nb_pixels = 2359296;
// //     let scale = 1.0;
// //     let mut pixels = Vec::with_capacity(nb_pixels);
    
// //     let mut bit_cursor = offset_grille_3;
// //     let valeur_manquante = (1_u64 << largeur_pixel) - 1; // 2047 en 11 bits
    
// //     for _ in 0..nb_pixels {
// //         if bit_cursor + largeur_pixel > max_bits { break; }
        
// //         let valeur_brute = extract_bits(&donnees, bit_cursor, largeur_pixel);
// //         bit_cursor += largeur_pixel;
        
// //         if valeur_brute == valeur_manquante {
// //             pixels.push(f64::NAN);
// //         } else {
// //             let vraie_valeur = (valeur_brute as f64 + reference) / 10_f64.powf(scale);
// //             pixels.push(vraie_valeur);
// //         }
// //     }
    
// //     // On renvoie un Tuple : (Image, Offset Trouvé, Référence Dynamique)
// //     Ok((pixels, offset_grille_3, reference))
// // }




// #[pymodule]
// fn bufr_decode_rust(m: &Bound<'_, PyModule>) -> PyResult<()> {
//     // m.add_function(wrap_pyfunction!(check_tables, m)?)?;
//     // m.add_function(wrap_pyfunction!(test_decode_bits, m)?)?;
//     // m.add_function(wrap_pyfunction!(lire_en_tete_bufr, m)?)?;
//     // m.add_function(wrap_pyfunction!(explorer_sections_bufr, m)?)?;
//     // m.add_function(wrap_pyfunction!(lire_section_3, m)?)?;
//     // m.add_function(wrap_pyfunction!(decodage_rapide_radar, m)?)?;
//     // m.add_function(wrap_pyfunction!(decodage_image_radar, m)?)?;
//     // m.add_function(wrap_pyfunction!(decodage_expert_radar, m)?)?;
//     m.add_function(wrap_pyfunction!(decodage_expert_radar, m)?)?;
//     Ok(())
// }



use pyo3::prelude::*;

mod bit_reader;
mod decoder;

use decoder::decodage_expert_radar;

/// Entry point for the PyO3 module.
/// Registers the Rust functions exposed to Python.
#[pymodule]
fn bufr_decode_rust(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(decodage_expert_radar, m)?)?;
    Ok(())
}
