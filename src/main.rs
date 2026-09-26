// use rustxm::run;

// #[tokio::main]
// async fn main() {
//     run().await;
// }


#[derive(Debug)]
struct MyStruct {
    field1: String,
    field2: i32,
}

fn main() 
{
    let tmp=MyStruct{
        
        field1: String::from("Hello"),
        field2: 42,
    };
    println!("MyStruct: {:?}", tmp);
}

