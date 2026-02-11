use std::ops::Index;

fn main() {
    println!("Hello, world!");
    let mut var1 = "S";
    //var1 = "S1" -- error, var1 must be mut
    var1 = "S1";
    println!("Variable1 value: {}",var1 );
    let dec_num: f32 = 62.2889;
    let int_num = dec_num.clone() as u16;
    println!("{}",int_num);
    let var2 = String::from ("Marko");
    let int_num2: i8 = 27;
    println!("Name: {}, age: {}", var2, int_num2);
    let int_num3: i8 = var2.len() as i8;
    println!("String lenght: {}", int_num3);
    let int_num4:i8 = int_num2 % int_num3; // 1; -- provera IF, Else

    println!("Number: {}", int_num2 % int_num3);

    if int_num4 > 1
    {
        if   int_num4 ==2{
        println!("Uslov je 2");
    }  
    }
    else {
        println!("Uslov nije zadovoljen");
    }
    let arr1: [i32; 5] = [1,2,3,4,5];
     println!("First member of array: {}", arr1[1]);

   for value in arr1 {
    println!("Array: {}", value);
}
}
