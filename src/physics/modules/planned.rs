/// Metadata for physics domains that are intentionally planned as future
/// plugins/modules and are NOT yet implemented in BARAKUDA.
///
/// Keeping this honest list visible in the UI respects the rule that we must
/// never claim a physics law is supported before its implementation exists.
#[derive(Debug, Clone, Copy)]
pub struct PlannedModuleInfo {
    pub name: &'static str,
    pub category: &'static str,
    pub description: &'static str,
}

pub const PLANNED_MODULES: &[PlannedModuleInfo] = &[
    PlannedModuleInfo {
        name: "Elektromagnetisme",
        category: "Gaya Medan",
        description: "Gaya Coulomb & Lorentz untuk partikel bermuatan dalam medan E/B.",
    },
    PlannedModuleInfo {
        name: "Fluida & Apung (SPH)",
        category: "Mekanika Kontinu",
        description: "Simulasi cairan, tekanan hidrostatis, dan gaya Archimedes.",
    },
    PlannedModuleInfo {
        name: "Pegas & Sendi (Joints)",
        category: "Konstrain",
        description: "Hukum Hooke, pendulum, engsel, dan rantai pegas antar-benda.",
    },
    PlannedModuleInfo {
        name: "Termodinamika Dasar",
        category: "Energi & Panas",
        description: "Tumbukan gas ideal, distribusi suhu, dan perpindahan kalor.",
    },
];
