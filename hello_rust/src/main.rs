use std::{arch::x86_64::_mm_test_all_ones, string};



fn main() {

    /*===========================================
    |       VARIABLES ET TYPES DE DONNEES       |
    =============================================*/

    //Definition variable
    let name="Didir";
    let age="25";

    // println! avec ! pour faire appel à une macro
    println!("Bonjour , je m'applle {} et j'ai {} ans", name,age);

    // Définition de plusieurs variables et opérations
    let x=5;
    let y=10;
    let sum=x+y;

    println!("La somme de {} et {} est égale à {}", x,y,sum);

    // immutabilité des variables
    let mut z=5;
    println!("z = {}", z);

    z=10;
    println!("z = {}", z);

    /*=====================================
    |      TYPES DE DONNEES COMPOSEES     |
    ======================================*/
    /* ENTIER */
    let age : i32 = 25; // i32 = entier 32 bits
    let count: u32 =100; // u32 = entier non signé 32 bits (positif uniquement)
    
    /* FLOTTANT */
    let price: f64 = 19.99; // f64 = nombre à virgule (64 bits)

    /* BOOLEEN */
    let is_learning: bool = true; // bool = true ou false

    /* CARACTERE */
    let name: &str="Didir"; // &str = chaîne de caractères (référence)
    let city: String=String::from("Paris"); // String = chaîne de caractères (modifiable)

    println!("Age: {}, Prix: {}",age,price);
    println!("Apprentissage: {}",is_learning);
    println!("Nom: {}, Ville:{}", name,city);

    /*=====================================
    |    CONDITIONS if / else if / else   |
    ======================================*/
    let age: i32=20;

    // if/else
    if age >=18 {
        println!("Majeur");
    }
    else{
        println!("Mineur");
    }

    // if /else if / else

    let score: u32=40;

    if score >=90{
        println!{"Exelent !"};
    } else if score >=70 {
        println!{"Bien !"};
    }else{
        println!{"Peut mieux faire"}
    }

    // if comme expresssion
    let status = if age >=18 {"adulte"} else {"mineur"};
    println!("Status: {}",status);

    /*=====================================
    |              BOUCLE                 |
    ======================================*/

    // Boucle for
    println!{"====== Boucle for exclusive ======"};
    for i in 0..5 { // 0..5 = de 0 à 4 (5 exlus)
        println!{"i={}",i};
    }

    println!{"======Boucle for inclusive======="};
    for i in 0..=5 {
        println!{"i={}",i};
    }

    println!("=====Boucle While=========");
    let mut count=0;
    while count<3{
        println!("count={}",count);
        count+=1;
    }

    println!("=====Boucle infinie=====");
    let mut x=0;
    loop{
        println!("x={}",x);
        x+=1;
        if x == 3 {
            break; // permet de sortir de la boucle 
        }
    }

    /*=================================================
    |               FONCTION                           |
    | * fonction sont definies en dehors du main       |
    ===================================================*/

    // Appel de fonctions
    dire_bonjour();

    let result = additionner(5,3);
    println!("Resultat de additionner : {}", result);

    let nombre: i32=-5;
    let carre= calculer_carre(nombre);
    println!("le carre de {} et {}",nombre , carre);

    afficher_info("Didir", 22);

    /*=================================================
    |               TABLEAU & VECTEUR                  |
    ====================================================*/
    // ARRAY : taille fixe , définition à la compilation
    println!("====ARRAY====");
    let nombres: [i32;5]=[1,2,3,4,5];
    println!("Premier élement:{}",nombres[0]);
    println!("La longueur de l'array est : {}", nombres.len());

    // VECTOR : taille dynamique (comme une liste)
    println!("====VECTOR====");
    let mut vecteur= vec![10,20,30];
    println!("Vector initial: {:?}",vecteur); // {:?}=debug print

    // Ajout element
    vecteur.push(40);
    println!("Vector après ajout: {:?}",vecteur);
    // Accéder à un élément
    println!("Element de l'index 1:{}", vecteur[1]);
    //Boucle sur un vecteur
    println!("===Boucle sur vecteur===");
    for n in &vecteur{
        println!(" - {}",n);
    }

    /*=================================================
    |                   OWNERSHIP                      |
    ==================================================*/
    // Exemple 1: Move (déplacement)
    println!("===Ownership Move===");
    let s1=String::from("Bonjour"); // defintion chaine de caractères modifiable
    let s2=s1; // s1 est déplacé vers s2
    //println!("{}", s1); // Erreur : s1 n'est plus valide
    println!("{}", s2);

    // Exemple 2: Clone (copie explicite)
    println!("===Ownership Clone===");
    let s3=String::from("Salut"); 
    let s4=s3.clone(); // copie de s3 vers s4
    println!("{}", s3); // s3 est toujours valide
    println!("{}", s4); // s4 est une copie de s3

    //Exemple 3: Type Copy (types simples)
    println!("===Ownership Type Copy===");
    let a: i32=10;
    let b=a; // copie de a vers b
    println!("a={}, b={}", a,b); // a et b sont valides

    /*===================================================================
    |                           BORROWING                                |
    |* Move -> deplace une valeur vers une autre en supprimant l'ancienne|
    |* Borrow -> partage une valeur issue d'une autre sans la supprimer  |
    ====================================================================*/

    println!("===Borrowing avec référence===");
    let s1=String::from("Bonjour");
    //Emprunt immutable (lecture seule) -> on prete s1 avec "&" d"un maniere on donne juste son adresse
    afficher_texte(&s1);
    println!("s1 existe toujours : {}",s1);

    //On peut emprunter plusieurs fois
    afficher_texte(&s1);
    afficher_texte(&s1);

    /*======================================================================================================
    |                   BORROWING MUTABLE                                                                  |
    |* &mut -> permet de modifier une valeur empruntée mais celle ci doit etre mutable de base             |
    |* une seule référence mutable à la fois (pas de data race)                                            |
    ===================================================================================================== */
    println!("====Borrowing Mutable====");
    let mut texte=String::from("Hello");
    println!("Avant modification: {}",texte);

    //Emprunt mutable pour modifier
    modifie_texte(&mut texte);
    println!("Apres modification: {}", texte);

    //Règle importante: impossible d'avoir emprunt mutable + immutable en meme temps
    let mut nombre=10;
    ajoute_cinq(&mut nombre);
    println!("Nombre après ajout:{}", nombre);

    println!("====Test regles de borrowing====");

    println!("==plusieurs emprunt immutable==");
    let r1 = &texte;
    let r2=&texte;
    //let r3 = &mut texte; // ==> /!\ on ne peut pas avoir en meme temps ref immutable (&) et mutable (&mut)
    println!("r1:{} , r2:{}",r1,r2); // ==> Apres cette ligne les emprunt immutable sont liberes

    let r3=&mut texte;
    r3.push_str(" modifié");
    println!("r3: {}",r3);
    
}

/*===================================
Zone definition fonction 
=================================== */
// fonction sans parametres ni retour
fn dire_bonjour(){
    println!("Bonjour Didir");
}

// fonction avec parametres et retour
fn additionner (a: i32 , b: i32)->i32{
    a+b // ici pas de "return" ni ";" le retour est implicite
}

// fonction avec retour explicite
fn calculer_carre(x: i32)->i32{
    return x*x;
}

// fonction avec plusieur type de parametres
fn afficher_info(nom: &str,age: i32){
    println!(" {} a {}", nom , age);
}

//fonction pour afficher texte
fn afficher_texte(texte: &String){
    println!("le texte est : {}", texte);
}

//fonction qui modifie une valeur empruntée
fn modifie_texte(texte: &mut String) {
    texte.push_str("World!");
}

fn ajoute_cinq(n: &mut i32){
    *n+=5; // "*" pour déréférencer et modifier
}