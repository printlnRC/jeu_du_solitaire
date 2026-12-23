mod carte;

use rand::seq::SliceRandom;
use rand::thread_rng;

fn main() {
    let mut deck = carte::create_deck();
    deck.shuffle(&mut thread_rng());
    println!("Nombre de cartes : {}", deck.len());
    println!("une carte aléatoire : {:?}", deck.choose(&mut thread_rng()));
 }

