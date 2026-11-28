//! Break / sever marks on hitzone rows, from the game's reward tables (preview/breakability.py).
//! Legend words in the mod's language order: en, zh-Hans, zh-Hant, ja, ko, de, fr, it, es.
pub const BREAK:[&str;9]=["Breakable","可破坏","可破壞","部位破壊可能","부위 파괴 가능","Brechbar","Destructible","Rompibile","Rompible"];
pub const SELECTED:[&str;9]=["Selected part","所选部位","所選部位","選択部位","선택 부위","Gewählter Körperteil","Partie sélectionnée","Parte selezionata","Parte seleccionada"];
/// Legend for the yellow weak-point cells (cut, impact or shot hitzone 45 and up)
pub const WEAK:[&str;9]=["Weak point (45+)","弱点（45以上）","弱點（45以上）","弱点（45以上）","약점 (45 이상)","Schwachpunkt (45+)","Point faible (45+)","Punto debole (45+)","Punto débil (45+)"];
/// Roar strength under the hitzone diagram (tools/export_roars.py): label, then none / small / large
pub const ROAR:[&str;9]=["Roar","咆哮","咆哮","咆哮","포효","Brüllen","Rugissement","Ruggito","Rugido"];
pub const ROAR_NONE:[&str;9]=["None","无","無","なし","없음","Keins","Aucun","Nessuno","Ninguno"];
pub const ROAR_SMALL:[&str;9]=["Small","小","小","小","소","Klein","Petit","Piccolo","Pequeño"];
pub const ROAR_LARGE:[&str;9]=["Large","大","大","大","대","Groß","Grand","Grande","Grande"];
/// Kinsect extract colours for the selected-part panel (the game's own words: 붉은 진액, 赤エキス, ...)
pub const EXTRACT_RED:[&str;9]=["Red Extract","红色精华","紅色萃取液","赤エキス","붉은 진액","Roter Extrakt","Extrait rouge","Estratto rosso","Extracto rojo"];
pub const EXTRACT_ORANGE:[&str;9]=["Orange Extract","橙色精华","橙色萃取液","橙エキス","주황 진액","Oranger Extrakt","Extrait orange","Estratto arancione","Extracto naranja"];
pub const EXTRACT_WHITE:[&str;9]=["White Extract","白色精华","白色萃取液","白エキス","흰 진액","Weißer Extrakt","Extrait blanc","Estratto bianco","Extracto blanco"];
pub const EXTRACT_GREEN:[&str;9]=["Green Extract","绿色精华","綠色萃取液","緑エキス","초록 진액","Grüner Extrakt","Extrait vert","Estratto verde","Extracto verde"];
/// Tremor badge under the roar badge (none reuses ROAR_NONE)
pub const TREMOR:[&str;9]=["Tremor","振动","震動","振動","진동","Beben","Secousse","Tremore","Temblor"];
pub const TREMOR_YES:[&str;9]=["Yes","有","有","あり","있음","Ja","Oui","Sì","Sí"];
pub const TREMOR_G:[&str;9]=["G Rank only","仅G级","僅G級","G級のみ","G급만","Nur G-Rang","Rang G seul","Solo grado G","Solo rango G"];
pub const SEVER:[&str;9]=["Severable","可切断","可切斷","切断可能","절단 가능","Abtrennbar","Sectionnable","Recidibile","Cortable"];
