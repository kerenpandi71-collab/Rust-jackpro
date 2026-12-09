#[derive(Clone, Copy)]
pub struct WeaponDef {
    pub name: &'static str,
    pub dmg: f32,
    pub rate: f32,
    pub spread: f32,
    pub pellets: i32,
    pub price: i32,
    pub pack: i32,
}

pub const WEAPONS: [WeaponDef; 4] = [
    WeaponDef {
        name: "Pistol",
        dmg: 34.0,
        rate: 0.30,
        spread: 0.035,
        pellets: 1,
        price: 300,
        pack: 60,
    },
    WeaponDef {
        name: "SMG",
        dmg: 20.0,
        rate: 0.10,
        spread: 0.09,
        pellets: 1,
        price: 800,
        pack: 120,
    },
    WeaponDef {
        name: "Shotgun",
        dmg: 16.0,
        rate: 0.95,
        spread: 0.28,
        pellets: 5,
        price: 1200,
        pack: 24,
    },
    WeaponDef {
        name: "Rifle",
        dmg: 45.0,
        rate: 0.20,
        spread: 0.02,
        pellets: 1,
        price: 2000,
        pack: 90,
    },
];

pub const ARMOR_PRICE: i32 = 500;
pub const HEAL_PRICE: i32 = 200;
pub const SPRAY_PRICE: i32 = 200;
pub const HOSPITAL_PRICE: i32 = 100;
