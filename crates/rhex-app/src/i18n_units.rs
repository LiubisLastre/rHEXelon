//! Nombres españoles propios para las 169 unidades del conversor.
//!
//! Las etiquetas inglesas del catálogo del núcleo son la fuente de verdad y
//! la clave de traducción. Los símbolos entre corchetes se conservan. Las
//! unidades desconocidas caen en la etiqueta canónica inglesa.

#![allow(clippy::too_many_lines)]

/// Etiqueta española de una unidad, si existe una entrada propia.
#[must_use]
pub fn spanish(label: &str) -> Option<&'static str> {
    Some(match label {
        // Ángulo (minute y second se resuelven por categoría en i18n).
        "radian" => "radián",
        "point" => "punto",
        "degree" => "grado",
        "grad" => "grado centesimal",
        "minute" => "minuto",
        "second" => "segundo",

        // Área.
        "square kilometre [km^2]" => "kilómetro cuadrado [km^2]",
        "hectare [ha]" => "hectárea [ha]",
        "morga" => "morga",
        "acre [ac]" => "acre [ac]",
        "are [a]" => "área [a]",
        "square metre [m^2]" => "metro cuadrado [m^2]",
        "square yard [yard^2]" => "yarda cuadrada [yard^2]",
        "square foot [ft^2]" => "pie cuadrado [ft^2]",
        "square decimetre [dm^2]" => "decímetro cuadrado [dm^2]",
        "square inch [in^2]" => "pulgada cuadrada [in^2]",
        "square centimetre [cm^2]" => "centímetro cuadrado [cm^2]",
        "square millimetre [mm^2]" => "milímetro cuadrado [mm^2]",

        // Energía.
        "kilowatt-hour [kWh]" => "kilovatio-hora [kWh]",
        "kilocalorie [kcal]" => "kilocaloría [kcal]",
        "mega electron volt [MeV]" => "megaelectronvoltio [MeV]",
        "metre-kilogram [kGm]" => "metro-kilogramo [kGm]",
        "calorie [cal]" => "caloría [cal]",
        "joule [J]" => "julio [J]",
        "erg [erg]" => "ergio [erg]",

        // Información.
        "brontobajt [BB]" => "brontobyte [BB]",
        "yottabajt [JB]" => "yottabyte [JB]",
        "zettabajt [ZB]" => "zettabyte [ZB]",
        "exabyte [EB]" => "exabyte [EB]",
        "petabyte [PB]" => "petabyte [PB]",
        "terabyte [TB]" => "terabyte [TB]",
        "gigabyte [GB]" => "gigabyte [GB]",
        "megabyte [MB]" => "megabyte [MB]",
        "kilobyte [kB]" => "kilobyte [kB]",
        "byte [B]" => "byte [B]",
        "yottabit [Yb]" => "yottabit [Yb]",
        "zettabit [Zb]" => "zettabit [Zb]",
        "exabit [Eb]" => "exabit [Eb]",
        "petabit [Pb]" => "petabit [Pb]",
        "terabit [Tb]" => "terabit [Tb]",
        "gigabit [Gb]" => "gigabit [Gb]",
        "megabit [Mb]" => "megabit [Mb]",
        "kilobit [kb]" => "kilobit [kb]",
        "bit [b]" => "bit [b]",

        // Longitud.
        "parsec [pc]" => "pársec [pc]",
        "light year [ly]" => "año luz [ly]",
        "astronomical unit [AU]" => "unidad astronómica [AU]",
        "verst" => "versta",
        "cable-length" => "longitud de cable",
        "fathom [fm]" => "braza [fm]",
        "geographical mile" => "milla geográfica",
        "nautical mile [NM]" => "milla náutica [NM]",
        "land mile" => "milla terrestre",
        "english yard" => "yarda inglesa",
        "english foot [ft]" => "pie inglés [ft]",
        "pica" => "pica",
        "inch [in.]" => "pulgada [in.]",
        "kilometre [km]" => "kilómetro [km]",
        "metre [m]" => "metro [m]",
        "decimetre [dm]" => "decímetro [dm]",
        "centimetre [cm]" => "centímetro [cm]",
        "millimetre [mm]" => "milímetro [mm]",
        "mil (thou)" => "milésima (thou)",
        "micrometer" => "micrómetro",

        // Masa.
        "quintal" => "quintal",
        "cental [cwt]" => "quintal corto [cwt]",
        "pound mass [Lb]" => "libra [Lb]",
        "pharmacist pound [lb]" => "libra farmacéutica [lb]",
        "ounce apothecary [oz ap]" => "onza farmacéutica [oz ap]",
        "ounce [oz]" => "onza [oz]",
        "drachm" => "dracma",
        "skrupel" => "escrópulo",
        "carat" => "quilate",
        "grain" => "grano",
        "ton [t]" => "tonelada [t]",
        "kilogram [kg]" => "kilogramo [kg]",
        "hectogram [hg]" => "hectogramo [hg]",
        "decagram [dag]" => "decagramo [dag]",
        "gram [g]" => "gramo [g]",
        "miligram [mg]" => "miligramo [mg]",
        "microgram [micro g]" => "microgramo [micro g]",
        "nanogram [ng]" => "nanogramo [ng]",
        "pikogram [pg]" => "picogramo [pg]",

        // Potencia.
        "kilocalorie per second [kcal/s]" => "kcal por segundo [kcal/s]",
        "kilowatt [kW]" => "kilovatio [kW]",
        "horsepower [KM]" => "caballo de vapor [KM]",
        "watt [W]" => "vatio [W]",

        // Prefijos.
        "tera (1E+12) [T]" => "tera (1E+12) [T]",
        "giga (1E+09) [G]" => "giga (1E+09) [G]",
        "mega (1E+06) [M]" => "mega (1E+06) [M]",
        "kilo (1E+03) [k]" => "kilo (1E+03) [k]",
        "hecto (1E+02) [h]" => "hecto (1E+02) [h]",
        "deca (1E+01) [da]" => "deca (1E+01) [da]",
        "one" => "uno",
        "decy (1E-01) [d]" => "deci (1E-01) [d]",
        "centi (1E-02) [c]" => "centi (1E-02) [c]",
        "milli (1E-03) [m]" => "mili (1E-03) [m]",
        "micro (1E-06)" => "micro (1E-06)",
        "nano (1E-09) [n]" => "nano (1E-09) [n]",
        "pico (1E-12) [p]" => "pico (1E-12) [p]",
        "femto (1E-15) [f]" => "femto (1E-15) [f]",
        "atto (1E-18) [a]" => "atto (1E-18) [a]",

        // Presión.
        "ton per inch^2" => "tonelada por pulgada^2",
        "ton per foot^2" => "tonelada por pie^2",
        "standard atmosphere [atm]" => "atmósfera estándar [atm]",
        "technical atmosphere [at]" => "atmósfera técnica [at]",
        "kilogram per centimetre^2" => "kg por centímetro^2",
        "kilogram per metre^2" => "kg por metro^2",
        "gram per centimetre^2 [g/cm^2]" => "g por centímetro^2 [g/cm^2]",
        "bar [bar]" => "bar [bar]",
        "pound per inch^2 [PSI]" => "libra por pulgada^2 [PSI]",
        "pound per foot^2" => "libra por pie^2",
        "meter water [m H2O]" => "metro de agua [m H2O]",
        "foot of water" => "pie de agua",
        "inch water" => "pulgada de agua",
        "millimeter water [mm H2O]" => "milímetro de agua [mm H2O]",
        "inch of mercury [inHg]" => "pulgada de mercurio [inHg]",
        "centimeter of mercury [cmHg]" => "centímetro de mercurio [cmHg]",
        "millimetre of mercury [mmHg]" => "milímetro de mercurio [mmHg]",
        "megapascal [MPa]" => "megapascal [MPa]",
        "kilopascal [kPa]" => "kilopascal [kPa]",
        "hectopascal [hPa]" => "hectopascal [hPa]",
        "milibar [mBar]" => "milibar [mBar]",
        "pascal [Pa]" => "pascal [Pa]",

        // Cantidad.
        "ream" => "resma",
        "gross" => "gruesa",
        "kopa" => "kopa",
        "mendel" => "mendel",
        "tuzin" => "docena",
        "unit" => "unidad",

        // Velocidad.
        "light speed [c]" => "velocidad de la luz [c]",
        "4th cosmic speed" => "cuarta velocidad cósmica",
        "3rd cosmic speed" => "tercera velocidad cósmica",
        "2nd cosmic speed" => "segunda velocidad cósmica",
        "1st cosmic speed" => "primera velocidad cósmica",
        "kilometre per second [km/s]" => "kilómetro por segundo [km/s]",
        "metre per second [m/s]" => "metro por segundo [m/s]",
        "knot [kn]" => "nudo [kn]",
        "mile per hour [mph]" => "milla por hora [mph]",
        "kilometre per hour [km/h]" => "kilómetro por hora [km/h]",

        // Temperatura.
        "Kelvin [K]" => "kelvin [K]",
        "Celsjusz [C]" => "Celsius [C]",
        "Fahrenheit [F]" => "Fahrenheit [F]",
        "Reaumur [R]" => "Réaumur [R]",
        "Rankin [Rank]" => "Rankine [Rank]",

        // Tiempo.
        "day" => "día",
        "hour [h]" => "hora [h]",
        "minute [min]" => "minuto [min]",
        "second [s]" => "segundo [s]",

        // Volumen.
        "register ton [RT]" => "tonelada de registro [RT]",
        "cubic metre [m^3]" => "metro cúbico [m^3]",
        "kubik" => "kubik",
        "cubic yard [yard^3]" => "yarda cúbica [yard^3]",
        "barrel" => "barril",
        "bushel (english)" => "bushel (RU)",
        "bushel (US)" => "bushel (EE. UU.)",
        "cubic foot [ft^3]" => "pie cúbico [ft^3]",
        "imperial gallon" => "galón imperial",
        "US gallon" => "galón (EE. UU.)",
        "butla" => "botella",
        "quart (english)" => "cuarto (RU)",
        "cubic decymetre [dm^3]" => "decímetro cúbico [dm^3]",
        "litre [l]" => "litro [l]",
        "quart (US)" => "cuarto (EE. UU.)",
        "cubic centymetre [ccm]" => "centímetro cúbico [ccm]",
        "mililitre [ml]" => "mililitro [ml]",
        "ounce (US)" => "onza (EE. UU.)",
        "cubic inch [in^3]" => "pulgada cúbica [in^3]",
        "milimetre [mm^3]" => "milímetro cúbico [mm^3]",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::spanish;

    #[test]
    fn todas_las_unidades_del_catalogo_tienen_nombre_espanol_propio() {
        let mut missing = Vec::new();
        let mut count = 0;
        for category in rhex_core::categories() {
            for unit in category.units() {
                count += 1;
                if spanish(unit.label).is_none() {
                    missing.push(unit.label);
                }
            }
        }
        assert_eq!(count, 169);
        assert!(missing.is_empty(), "unidades sin traducción: {missing:#?}");
        assert_eq!(spanish("degree"), Some("grado"));
        assert_eq!(spanish("unidad inexistente"), None);
    }
}
