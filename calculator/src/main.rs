/*================================================================================ 
*                           SIMPLER CALCULATOR                                   *
*    concept learned:                                                            *                          
*       - input/output                                                           *
*       - conversion string to number                                            *                
*       - trim() : remove white space                                            *                
*       - parse() : convert string to number                                     *                        
*       - expect() : manage error                                                *            
*       - match() : conditional control flow                                     *                        
==================================================================================*/

use core::num;
use std::{io};

fn main() {
    let mut x = true;
    while x{
        /*=================================
        INPUT - zone
        ================================== */
        println!("=== Enter your first number ====\n");
        let mut number_one = String::new();
        io::stdin()
            .read_line(&mut number_one)
            .expect("ERROR-Reading");

        
        /*=================================
        TRANSFORMATION
        *trim() - remove white space
        *parse() - convert string to number
        *expect() - manage error
        *match 
        ================================== */
        let a: f64 = match number_one.trim().parse(){
            Ok(num) => num,
            Err(_) => {
                println!("ERROR - Please provide for the first argument a number ");
                continue; // permet de Recommencer la boucle
            }
        };



        println!("=== Select your calculated * + - / ===\n");
        let mut calculated = String::new();
        io::stdin()
            .read_line(&mut calculated)
            .expect("ERROR-Reading");


        println!("=== Enter your second number ====\n");
        let mut second_number = String::new();
        io::stdin()
            .read_line(&mut second_number)
            .expect("ERROR-Reading");

        let b: f64 = match second_number.trim().parse(){
            Ok(num)=> num,
            Err(_)=>{
                println!("ERROR - Please provide for the second argument a number ");
                continue;
            }
        };

        

        let calculated = calculated.trim();

        /*=================================
        CALCULATION LOOP
        ================================== */
        if calculated == "+" {
            println!("result of {}+{}= {}", a, b, addition(a, b));
        } else if calculated == "-" {
            println!("result {}-{}= {}", a, b, substration(a, b));
        } else if calculated == "*" {
            println!("result {}*{}= {}", a, b, multiplication(a, b));
        } else if calculated == "/" {
            if b == 0.0 {
                println!("ERROR - Division by 0")
            } else {
                println!("result {}/{}= {}", a, b, division(a, b));
            }
        }else {
            println!("ERROR use only / * + -  for your calculated");
        }

        println!("Do you whant make  calcule ? Yes/No");
        let mut answer: String = String::new();
        io::stdin().read_line(&mut answer).expect("ERROR-Reading");
        let answer = answer.trim();

        if answer == "No" {
            break;
        }
    }
}

//adition
fn addition(a: f64, b: f64) -> f64 {
    a + b
}
//substration
fn substration(a: f64, b: f64) -> f64 {
    a - b
}
//division
fn division(a: f64, b: f64) -> f64 {
    a / b
}
//multiplication
fn multiplication(a: f64, b: f64) -> f64 {
    a * b
}
