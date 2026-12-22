//! Tablas de unidades propias derivadas de las mediciones del oráculo.
//!
//! Los factores no son constantes modernas: se calcularon como un valor
//! interior al intervalo decimal compatible con ambos sentidos observados
//! de cada conversión (`unidades-mediciones-1.json`). Cada valor se redondeó a
//! 24 cifras, por encima de las 15 cifras de presentación y dentro del
//! Extended de 64 bits de mantisa. El laboratorio de pruebas comprueba las
//! 310 cadenas originales.

use super::{CategoryInfo, UnitInfo};

const ANGLE: &[UnitInfo] = &[
    UnitInfo {
        label: "radian",
        factor: "1.0",
        offset: "0",
    },
    UnitInfo {
        label: "point",
        factor: "2.00712863979347781809225E-1",
        offset: "0",
    },
    UnitInfo {
        label: "degree",
        factor: "1.74532925199433021286733E-2",
        offset: "0",
    },
    UnitInfo {
        label: "grad",
        factor: "1.57079632679489746573627E-2",
        offset: "0",
    },
    UnitInfo {
        label: "minute",
        factor: "2.90888208665721727996202E-4",
        offset: "0",
    },
    UnitInfo {
        label: "second",
        factor: "4.84813681109536076571727E-6",
        offset: "0",
    },
];

const AREA: &[UnitInfo] = &[
    UnitInfo {
        label: "square kilometre [km^2]",
        factor: "1.0",
        offset: "0",
    },
    UnitInfo {
        label: "hectare [ha]",
        factor: "1E-2",
        offset: "0",
    },
    UnitInfo {
        label: "morga",
        factor: "5.5E-3",
        offset: "0",
    },
    UnitInfo {
        label: "acre [ac]",
        factor: "4.0468564000000009256729E-3",
        offset: "0",
    },
    UnitInfo {
        label: "are [a]",
        factor: "1E-4",
        offset: "0",
    },
    UnitInfo {
        label: "square metre [m^2]",
        factor: "1E-6",
        offset: "0",
    },
    UnitInfo {
        label: "square yard [yard^2]",
        factor: "8.361E-7",
        offset: "0",
    },
    UnitInfo {
        label: "square foot [ft^2]",
        factor: "9.29E-8",
        offset: "0",
    },
    UnitInfo {
        label: "square decimetre [dm^2]",
        factor: "1E-8",
        offset: "0",
    },
    UnitInfo {
        label: "square inch [in^2]",
        factor: "6.4516E-10",
        offset: "0",
    },
    UnitInfo {
        label: "square centimetre [cm^2]",
        factor: "1E-10",
        offset: "0",
    },
    UnitInfo {
        label: "square millimetre [mm^2]",
        factor: "1E-12",
        offset: "0",
    },
];

const ENERGY: &[UnitInfo] = &[
    UnitInfo {
        label: "kilowatt-hour [kWh]",
        factor: "1.0",
        offset: "0",
    },
    UnitInfo {
        label: "kilocalorie [kcal]",
        factor: "1.163000000000000517535E-3",
        offset: "0",
    },
    UnitInfo {
        label: "mega electron volt [MeV]",
        factor: "4.45052777777778E-20",
        offset: "0",
    },
    UnitInfo {
        label: "metre-kilogram [kGm]",
        factor: "2.72406944444444348790663E-6",
        offset: "0",
    },
    UnitInfo {
        label: "calorie [cal]",
        factor: "1.163000000000000517535E-6",
        offset: "0",
    },
    UnitInfo {
        label: "joule [J]",
        factor: "2.77777777777777831790123E-7",
        offset: "0",
    },
    UnitInfo {
        label: "erg [erg]",
        factor: "2.77777777777777831790123E-14",
        offset: "0",
    },
];

const INFORMATION: &[UnitInfo] = &[
    UnitInfo {
        label: "brontobajt [BB]",
        factor: "1.0",
        offset: "0",
    },
    UnitInfo {
        label: "yottabajt [JB]",
        factor: "9.765625E-4",
        offset: "0",
    },
    UnitInfo {
        label: "zettabajt [ZB]",
        factor: "9.5367431640625E-7",
        offset: "0",
    },
    UnitInfo {
        label: "exabyte [EB]",
        factor: "9.31322574615479E-10",
        offset: "0",
    },
    UnitInfo {
        label: "petabyte [PB]",
        factor: "9.09494701772928E-13",
        offset: "0",
    },
    UnitInfo {
        label: "terabyte [TB]",
        factor: "8.88178419700125E-16",
        offset: "0",
    },
    UnitInfo {
        label: "gigabyte [GB]",
        factor: "8.67361737988404E-19",
        offset: "0",
    },
    UnitInfo {
        label: "megabyte [MB]",
        factor: "8.47032947254301E-22",
        offset: "0",
    },
    UnitInfo {
        label: "kilobyte [kB]",
        factor: "8.27180612553028E-25",
        offset: "0",
    },
    UnitInfo {
        label: "byte [B]",
        factor: "8.07793566946316E-28",
        offset: "0",
    },
    UnitInfo {
        label: "yottabit [Yb]",
        factor: "1.00974195868289542247074E-4",
        offset: "0",
    },
    UnitInfo {
        label: "zettabit [Zb]",
        factor: "1.00974195868289542247074E-7",
        offset: "0",
    },
    UnitInfo {
        label: "exabit [Eb]",
        factor: "1.00974195868289542247074E-10",
        offset: "0",
    },
    UnitInfo {
        label: "petabit [Pb]",
        factor: "1.00974195868289542247074E-13",
        offset: "0",
    },
    UnitInfo {
        label: "terabit [Tb]",
        factor: "1.00974195868289542247074E-16",
        offset: "0",
    },
    UnitInfo {
        label: "gigabit [Gb]",
        factor: "1.00974195868289542247074E-19",
        offset: "0",
    },
    UnitInfo {
        label: "megabit [Mb]",
        factor: "1.00974195868289542247074E-22",
        offset: "0",
    },
    UnitInfo {
        label: "kilobit [kb]",
        factor: "1.00974195868289542247074E-25",
        offset: "0",
    },
    UnitInfo {
        label: "bit [b]",
        factor: "1.00974195868289542247074E-28",
        offset: "0",
    },
];

const LENGTH: &[UnitInfo] = &[
    UnitInfo {
        label: "parsec [pc]",
        factor: "1.0",
        offset: "0",
    },
    UnitInfo {
        label: "light year [ly]",
        factor: "3.06561892417368786107632E-1",
        offset: "0",
    },
    UnitInfo {
        label: "astronomical unit [AU]",
        factor: "4.84763029812054455590991E-6",
        offset: "0",
    },
    UnitInfo {
        label: "verst",
        factor: "3.45683732987686061223128E-14",
        offset: "0",
    },
    UnitInfo {
        label: "cable-length",
        factor: "6.00129617627997066831517E-15",
        offset: "0",
    },
    UnitInfo {
        label: "fathom [fm]",
        factor: "5.92611795204148E-17",
        offset: "0",
    },
    UnitInfo {
        label: "geographical mile",
        factor: "2.34659753726506758006396E-13",
        offset: "0",
    },
    UnitInfo {
        label: "nautical mile [NM]",
        factor: "6.00129617627997066831517E-14",
        offset: "0",
    },
    UnitInfo {
        label: "land mile",
        factor: "5.2149837977965E-14",
        offset: "0",
    },
    UnitInfo {
        label: "english yard",
        factor: "2.96296176279974245235369E-17",
        offset: "0",
    },
    UnitInfo {
        label: "english foot [ft]",
        factor: "9.87653920933247E-18",
        offset: "0",
    },
    UnitInfo {
        label: "pica",
        factor: "1.46208684381075795990422E-19",
        offset: "0",
    },
    UnitInfo {
        label: "inch [in.]",
        factor: "8.23071937783539E-19",
        offset: "0",
    },
    UnitInfo {
        label: "kilometre [km]",
        factor: "3.24044069993519046788667E-14",
        offset: "0",
    },
    UnitInfo {
        label: "metre [m]",
        factor: "3.24044069993519046788667E-17",
        offset: "0",
    },
    UnitInfo {
        label: "decimetre [dm]",
        factor: "3.24044069993519046788667E-18",
        offset: "0",
    },
    UnitInfo {
        label: "centimetre [cm]",
        factor: "3.24044069993519046788667E-19",
        offset: "0",
    },
    UnitInfo {
        label: "millimetre [mm]",
        factor: "3.24044069993519046788667E-20",
        offset: "0",
    },
    UnitInfo {
        label: "mil (thou)",
        factor: "8.23071937783539E-22",
        offset: "0",
    },
    UnitInfo {
        label: "micrometer",
        factor: "3.24044069993519046788667E-23",
        offset: "0",
    },
];

const MASS: &[UnitInfo] = &[
    UnitInfo {
        label: "quintal",
        factor: "1.0",
        offset: "0",
    },
    UnitInfo {
        label: "cental [cwt]",
        factor: "5.080235E-1",
        offset: "0",
    },
    UnitInfo {
        label: "pound mass [Lb]",
        factor: "4.53592838E-3",
        offset: "0",
    },
    UnitInfo {
        label: "pharmacist pound [lb]",
        factor: "3.73241800000000096687385E-3",
        offset: "0",
    },
    UnitInfo {
        label: "ounce apothecary [oz ap]",
        factor: "3.11034800000000032746858E-4",
        offset: "0",
    },
    UnitInfo {
        label: "ounce [oz]",
        factor: "2.83495299999999959809155E-4",
        offset: "0",
    },
    UnitInfo {
        label: "drachm",
        factor: "3.88793499999999856334536E-5",
        offset: "0",
    },
    UnitInfo {
        label: "skrupel",
        factor: "1.29597800000000012765902E-5",
        offset: "0",
    },
    UnitInfo {
        label: "carat",
        factor: "2E-6",
        offset: "0",
    },
    UnitInfo {
        label: "grain",
        factor: "6.48E-7",
        offset: "0",
    },
    UnitInfo {
        label: "ton [t]",
        factor: "1E1",
        offset: "0",
    },
    UnitInfo {
        label: "kilogram [kg]",
        factor: "1E-2",
        offset: "0",
    },
    UnitInfo {
        label: "hectogram [hg]",
        factor: "1E-3",
        offset: "0",
    },
    UnitInfo {
        label: "decagram [dag]",
        factor: "1E-4",
        offset: "0",
    },
    UnitInfo {
        label: "gram [g]",
        factor: "1E-5",
        offset: "0",
    },
    UnitInfo {
        label: "miligram [mg]",
        factor: "1E-8",
        offset: "0",
    },
    UnitInfo {
        label: "microgram [micro g]",
        factor: "1E-11",
        offset: "0",
    },
    UnitInfo {
        label: "nanogram [ng]",
        factor: "1E-14",
        offset: "0",
    },
    UnitInfo {
        label: "pikogram [pg]",
        factor: "1E-17",
        offset: "0",
    },
];

const POWER: &[UnitInfo] = &[
    UnitInfo {
        label: "kilocalorie per second [kcal/s]",
        factor: "1.0",
        offset: "0",
    },
    UnitInfo {
        label: "kilowatt [kW]",
        factor: "2.3888012995079073927436E-1",
        offset: "0",
    },
    UnitInfo {
        label: "horsepower [KM]",
        factor: "1.75696036978644248462909E-1",
        offset: "0",
    },
    UnitInfo {
        label: "watt [W]",
        factor: "2.3888012995079073927436E-4",
        offset: "0",
    },
];

const PREFIX: &[UnitInfo] = &[
    UnitInfo {
        label: "tera (1E+12) [T]",
        factor: "1.0",
        offset: "0",
    },
    UnitInfo {
        label: "giga (1E+09) [G]",
        factor: "1E-3",
        offset: "0",
    },
    UnitInfo {
        label: "mega (1E+06) [M]",
        factor: "1E-6",
        offset: "0",
    },
    UnitInfo {
        label: "kilo (1E+03) [k]",
        factor: "1E-9",
        offset: "0",
    },
    UnitInfo {
        label: "hecto (1E+02) [h]",
        factor: "1E-10",
        offset: "0",
    },
    UnitInfo {
        label: "deca (1E+01) [da]",
        factor: "1E-11",
        offset: "0",
    },
    UnitInfo {
        label: "one",
        factor: "1E-12",
        offset: "0",
    },
    UnitInfo {
        label: "decy (1E-01) [d]",
        factor: "1E-13",
        offset: "0",
    },
    UnitInfo {
        label: "centi (1E-02) [c]",
        factor: "1E-14",
        offset: "0",
    },
    UnitInfo {
        label: "milli (1E-03) [m]",
        factor: "1E-15",
        offset: "0",
    },
    UnitInfo {
        label: "micro (1E-06)",
        factor: "1E-18",
        offset: "0",
    },
    UnitInfo {
        label: "nano (1E-09) [n]",
        factor: "1E-21",
        offset: "0",
    },
    UnitInfo {
        label: "pico (1E-12) [p]",
        factor: "1E-24",
        offset: "0",
    },
    UnitInfo {
        label: "femto (1E-15) [f]",
        factor: "1E-27",
        offset: "0",
    },
    UnitInfo {
        label: "atto (1E-18) [a]",
        factor: "1E-30",
        offset: "0",
    },
];

const PRESSURE: &[UnitInfo] = &[
    UnitInfo {
        label: "ton per inch^2",
        factor: "1.0",
        offset: "0",
    },
    UnitInfo {
        label: "ton per foot^2",
        factor: "6.94444612459219918599824E-3",
        offset: "0",
    },
    UnitInfo {
        label: "standard atmosphere [atm]",
        factor: "7.347974E-3",
        offset: "0",
    },
    UnitInfo {
        label: "technical atmosphere [at]",
        factor: "7.11167127827288096811181E-3",
        offset: "0",
    },
    UnitInfo {
        label: "kilogram per centimetre^2",
        factor: "7.11167127827288096811181E-3",
        offset: "0",
    },
    UnitInfo {
        label: "kilogram per metre^2",
        factor: "7.1116712768955E-7",
        offset: "0",
    },
    UnitInfo {
        label: "gram per centimetre^2 [g/cm^2]",
        factor: "7.10969265080816E-6",
        offset: "0",
    },
    UnitInfo {
        label: "bar [bar]",
        factor: "7.25188650382433E-3",
        offset: "0",
    },
    UnitInfo {
        label: "pound per inch^2 [PSI]",
        factor: "4.99999931954042E-4",
        offset: "0",
    },
    UnitInfo {
        label: "pound per foot^2",
        factor: "3.47222142152719E-6",
        offset: "0",
    },
    UnitInfo {
        label: "meter water [m H2O]",
        factor: "7.11410066025167E-4",
        offset: "0",
    },
    UnitInfo {
        label: "foot of water",
        factor: "2.16689223807697640351143E-4",
        offset: "0",
    },
    UnitInfo {
        label: "inch water",
        factor: "1.80455943761164661959736E-5",
        offset: "0",
    },
    UnitInfo {
        label: "millimeter water [mm H2O]",
        factor: "7.11410066025167E-7",
        offset: "0",
    },
    UnitInfo {
        label: "inch of mercury [inHg]",
        factor: "1.80616210452899225443002E-5",
        offset: "0",
    },
    UnitInfo {
        label: "centimeter of mercury [cmHg]",
        factor: "9.6691820050991E-5",
        offset: "0",
    },
    UnitInfo {
        label: "millimetre of mercury [mmHg]",
        factor: "9.6691820050991E-6",
        offset: "0",
    },
    UnitInfo {
        label: "megapascal [MPa]",
        factor: "7.25188650382433E-2",
        offset: "0",
    },
    UnitInfo {
        label: "kilopascal [kPa]",
        factor: "7.25188650382433E-5",
        offset: "0",
    },
    UnitInfo {
        label: "hectopascal [hPa]",
        factor: "7.25188650382433E-6",
        offset: "0",
    },
    UnitInfo {
        label: "milibar [mBar]",
        factor: "7.25188650382433E-6",
        offset: "0",
    },
    UnitInfo {
        label: "pascal [Pa]",
        factor: "7.25188650382433E-8",
        offset: "0",
    },
];

const QUANTITY: &[UnitInfo] = &[
    UnitInfo {
        label: "ream",
        factor: "1.0",
        offset: "0",
    },
    UnitInfo {
        label: "gross",
        factor: "2.880000000000001348E-1",
        offset: "0",
    },
    UnitInfo {
        label: "kopa",
        factor: "1.20000000000000048E-1",
        offset: "0",
    },
    UnitInfo {
        label: "mendel",
        factor: "3.00000000000000175E-2",
        offset: "0",
    },
    UnitInfo {
        label: "tuzin",
        factor: "2.39999999999999808E-2",
        offset: "0",
    },
    UnitInfo {
        label: "unit",
        factor: "2E-3",
        offset: "0",
    },
];

const SPEED: &[UnitInfo] = &[
    UnitInfo {
        label: "light speed [c]",
        factor: "1.0",
        offset: "0",
    },
    UnitInfo {
        label: "4th cosmic speed",
        factor: "4.33633986230453E-4",
        offset: "0",
    },
    UnitInfo {
        label: "3rd cosmic speed",
        factor: "5.57052890003735957989232E-5",
        offset: "0",
    },
    UnitInfo {
        label: "2nd cosmic speed",
        factor: "3.73258792762982E-5",
        offset: "0",
    },
    UnitInfo {
        label: "1st cosmic speed",
        factor: "2.63849602390991287196091E-5",
        offset: "0",
    },
    UnitInfo {
        label: "kilometre per second [km/s]",
        factor: "3.33564604792656092667079E-6",
        offset: "0",
    },
    UnitInfo {
        label: "metre per second [m/s]",
        factor: "3.33564604792656092667079E-9",
        offset: "0",
    },
    UnitInfo {
        label: "knot [kn]",
        factor: "1.71600457798888646674767E-9",
        offset: "0",
    },
    UnitInfo {
        label: "mile per hour [mph]",
        factor: "1.49084846975384362874169E-9",
        offset: "0",
    },
    UnitInfo {
        label: "kilometre per hour [km/h]",
        factor: "9.26568346646267E-10",
        offset: "0",
    },
];

const TEMPERATURE: &[UnitInfo] = &[
    UnitInfo {
        label: "Kelvin [K]",
        factor: "1",
        offset: "0",
    },
    UnitInfo {
        label: "Celsjusz [C]",
        factor: "1",
        offset: "273.15",
    },
    UnitInfo {
        label: "Fahrenheit [F]",
        factor: "0.555555555555555555555556",
        offset: "255.372222222222222222222",
    },
    UnitInfo {
        label: "Reaumur [R]",
        factor: "1.25",
        offset: "273.15",
    },
    UnitInfo {
        label: "Rankin [Rank]",
        factor: "0.555555555555555555555556",
        offset: "0",
    },
];

const TIME: &[UnitInfo] = &[
    UnitInfo {
        label: "day",
        factor: "1.0",
        offset: "0",
    },
    UnitInfo {
        label: "hour [h]",
        factor: "4.16666666666667E-2",
        offset: "0",
    },
    UnitInfo {
        label: "minute [min]",
        factor: "6.94444444444444E-4",
        offset: "0",
    },
    UnitInfo {
        label: "second [s]",
        factor: "1.15740740740740740740741E-5",
        offset: "0",
    },
];

const VOLUME: &[UnitInfo] = &[
    UnitInfo {
        label: "register ton [RT]",
        factor: "1.0",
        offset: "0",
    },
    UnitInfo {
        label: "cubic metre [m^3]",
        factor: "3.53144754034678969201146E-1",
        offset: "0",
    },
    UnitInfo {
        label: "kubik",
        factor: "3.53144754034678969201146E-1",
        offset: "0",
    },
    UnitInfo {
        label: "cubic yard [yard^3]",
        factor: "2.7001447893491533824253E-1",
        offset: "0",
    },
    UnitInfo {
        label: "barrel",
        factor: "5.61454250097115E-2",
        offset: "0",
    },
    UnitInfo {
        label: "bushel (english)",
        factor: "1.28435215594872344267293E-2",
        offset: "0",
    },
    UnitInfo {
        label: "bushel (US)",
        factor: "1.24441148426740159588382E-2",
        offset: "0",
    },
    UnitInfo {
        label: "cubic foot [ft^3]",
        factor: "1E-2",
        offset: "0",
    },
    UnitInfo {
        label: "imperial gallon",
        factor: "1.60536073736624646386733E-3",
        offset: "0",
    },
    UnitInfo {
        label: "US gallon",
        factor: "1.33665289402125973666149E-3",
        offset: "0",
    },
    UnitInfo {
        label: "butla",
        factor: "8.0305117067486E-4",
        offset: "0",
    },
    UnitInfo {
        label: "quart (english)",
        factor: "4.01172440583395E-4",
        offset: "0",
    },
    UnitInfo {
        label: "cubic decymetre [dm^3]",
        factor: "3.53144754034678969201146E-4",
        offset: "0",
    },
    UnitInfo {
        label: "litre [l]",
        factor: "3.53144754034678969201146E-4",
        offset: "0",
    },
    UnitInfo {
        label: "quart (US)",
        factor: "3.3407493731680621085556E-4",
        offset: "0",
    },
    UnitInfo {
        label: "cubic centymetre [ccm]",
        factor: "3.53144754034678969201146E-7",
        offset: "0",
    },
    UnitInfo {
        label: "mililitre [ml]",
        factor: "3.53144754034678969201146E-7",
        offset: "0",
    },
    UnitInfo {
        label: "ounce (US)",
        factor: "1.04426007345410899479013E-5",
        offset: "0",
    },
    UnitInfo {
        label: "cubic inch [in^3]",
        factor: "5.78698308436628E-6",
        offset: "0",
    },
    UnitInfo {
        label: "milimetre [mm^3]",
        factor: "3.53144754034678969201146E-10",
        offset: "0",
    },
];

pub(crate) const DATA: &[CategoryInfo] = &[
    CategoryInfo {
        name: "angle",
        units: ANGLE,
    },
    CategoryInfo {
        name: "area",
        units: AREA,
    },
    CategoryInfo {
        name: "energy",
        units: ENERGY,
    },
    CategoryInfo {
        name: "information",
        units: INFORMATION,
    },
    CategoryInfo {
        name: "length",
        units: LENGTH,
    },
    CategoryInfo {
        name: "mass",
        units: MASS,
    },
    CategoryInfo {
        name: "power",
        units: POWER,
    },
    CategoryInfo {
        name: "prefix",
        units: PREFIX,
    },
    CategoryInfo {
        name: "pressure",
        units: PRESSURE,
    },
    CategoryInfo {
        name: "quantity",
        units: QUANTITY,
    },
    CategoryInfo {
        name: "speed",
        units: SPEED,
    },
    CategoryInfo {
        name: "temperature",
        units: TEMPERATURE,
    },
    CategoryInfo {
        name: "time",
        units: TIME,
    },
    CategoryInfo {
        name: "volume",
        units: VOLUME,
    },
];
