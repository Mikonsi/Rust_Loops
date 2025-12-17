fn main() {
    let mut counter = 0;
    let gifts = [
        "Partridge in a pair tree",
        "French hens",
        "Turtledoves",
        "Calling Birds",
        "Golden Rings",
        "Geese a-laying",
        "Swans a-swimming",
        "Maids a-milking",
        "Ladies dancing",
        "Lords a-leaping",
        "Pipers piping",
        "Drummers drumming"
    ];
    for _gift in gifts.iter() {
    counter += 1;
    let suffix = match counter {
        1 => "st",
        2 => "nd",
        3 => "rd",
        _ => "th"
    };
        println!("On the {}{} day of Christmas my true love gave to me...", counter, suffix);
        if counter == 1 {
            println!("\tA {}", gifts[0]);
        } else {
        index_recursion((counter-1) as isize, &gifts);
        }
    }
}
// & means it's a reference, [&str] is a reference to a str inside an array
fn index_recursion(mut i: isize, gifts: &[&str]) {
    if i < 0 {
        return;
        }
    if i == 0 {
     println!("\tand a {}", gifts[i as usize]);   
    } else {
    println!("\t{} {}", (i+1), gifts[i as usize]);
    }

    index_recursion(i-1, gifts);    
}

