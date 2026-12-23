#[derive(Debug)]
pub struct Carte {
    name: String,
    catégorie: String,
    couleur: String,
    value: i32,
    texture: String,
}

pub fn create_deck() -> Vec<Carte> {
    let couleurs = ["Coeur", "Carreau", "Trefle", "Pique"];
    let catégories = [
        "As", "Deux", "Trois", "Quatre", "Cinq", "Six",
        "Sept", "Huit", "Neuf", "Dix", "Valet", "Dame", "Roi",
    ];

    let mut cartes: Vec<Carte> = Vec::new();

    for couleur in couleurs {
        for (index, catégorie) in catégories.iter().enumerate() {
            cartes.push(Carte {
                name: (index + 1).to_string(),
                catégorie: catégorie.to_string(),
                couleur: couleur.to_string(),
                value: (index + 1) as i32,
                texture: String::new(),
            });
        }
    }

    cartes
}