mod search;
mod store;

fn main() {
    let store = store::Store::open(store::Store::default_location());
    println!("{} entries", store.entries().len());
}
