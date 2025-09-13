use bandana_meta_macros::script;

#[script(name = "Coin")]
pub struct Coin;

#[script] // defaults name to "Teleport"
pub fn Teleport() {}

#[script(name = "Andrej")]
pub struct Andrej;

#[script(name = "Person")]
pub struct Person;

#[script(name = "Animal")]
pub struct Animal;
