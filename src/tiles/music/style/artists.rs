//! Artists whose style is known without asking anybody. They are also the ones for which the genre is not
//! enough: a group of men and one of women dance in different ways, and so do two kinds of Mexican music.
use super::super::lyrics::artist_names;
use super::{Heard, Style};

/// The names of each style, with ; between them.
const KNOWN: &[(Style, &str)] = &[
    (
        Style::KpopBoys,
        "
        BTS; 방탄소년단; RM; Jin; SUGA; Agust D; j-hope; Jimin; Jung Kook; EXO; BIGBANG;
        SEVENTEEN; Stray Kids; TOMORROW X TOGETHER; TXT; ENHYPEN; ATEEZ; NCT; NCT 127; NCT
        DREAM; WayV; SHINee; Super Junior; MONSTA X; GOT7; THE BOYZ; TREASURE; ZEROBASEONE;
        RIIZE; BOYNEXTDOOR; TWS; iKON; WINNER; ASTRO; 2PM; TVXQ!; PSY; G-DRAGON; TAEYANG;
        CORTIS",
    ),
    (
        Style::KpopGirls,
        "
        TWICE; 트와이스; MISAMO; NAYEON; JIHYO; TZUYU; BLACKPINK; JENNIE; ROSÉ; JISOO; LISA; IVE;
        아이브; LE SSERAFIM; NewJeans; aespa; ITZY; Red Velvet; (G)I-DLE; i-dle; NMIXX; STAYC;
        FIFTY FIFTY; ILLIT; BABYMONSTER; KISS OF LIFE; Girls' Generation; MAMAMOO; GFRIEND;
        OH MY GIRL; Apink; 2NE1; Wonder Girls; SISTAR; EVERGLOW; Kep1er; IZ*ONE; tripleS;
        MEOVV; KATSEYE; Hearts2Hearts; SUNMI; CHUNG HA; HyunA; VIVIZ; LOONA; QWER",
    ),
    (
        Style::Kpop,
        "
        IU; 아이유; TAEYEON; KARD; AKMU; ZICO; BIBI; HUNTR/X; Saja Boys",
    ),
    (
        Style::Showman,
        "
        Juan Gabriel; Raphael; Rocío Jurado; Freddie Mercury; Liberace",
    ),
    (
        Style::Ballad,
        "
        José José; Camilo Sesto; Marco Antonio Solís; Los Bukis; Leo Dan; Leonardo Favio;
        José Luis Perales; Roberto Carlos; Ana Gabriel; Yuri; Rocío Banquells; Dulce; Los
        Temerarios; Los Ángeles Negros; Los Terrícolas; Luis Miguel; Armando Manzanero; Los
        Panchos; Myriam Hernández; Ricardo Montaner; Franco de Vita; Reik; Sin Bandera;
        Adele; Whitney Houston; Céline Dion",
    ),
    (
        Style::Banda,
        "
        Valentín Elizalde; Chalino Sánchez; Banda MS de Sergio Lizárraga; Banda El Recodo;
        Banda El Recodo De Cruz Lizárraga; La Arrolladora Banda El Limón De René Camacho;
        Banda Machos; Banda Los Recoditos; La Adictiva; El Coyote y su Banda Tierra Santa;
        Sergio Gómez; K-Paz de la Sierra; Calibre 50; Julión Álvarez y su Norteño Banda;
        Espinoza Paz; Jenni Rivera; Lupillo Rivera; Joan Sebastian; El Chapo De Sinaloa;
        Sergio Vega; Christian Nodal; Grupo Firme; Carin Leon; El Fantasma; Gerardo Ortiz;
        Larry Hernández",
    ),
    (
        Style::Mariachi,
        "
        Vicente Fernández; Pedro Infante; Jorge Negrete; Javier Solís; José Alfredo Jiménez;
        Antonio Aguilar; Pepe Aguilar; Ángela Aguilar; Alejandro Fernández; Rocío Dúrcal;
        Lola Beltrán; Lucha Villa; Chavela Vargas; Aida Cuevas; Cuco Sánchez; Mariachi Vargas
        De Tecalitlan; Mariachi Sol De Mexico De Jose Hernandez; Linda Ronstadt",
    ),
    (
        Style::Corridos,
        "
        Peso Pluma; Natanael Cano; Junior H; Fuerza Regida; Eslabon Armado; Tito Double P;
        Gabito Ballesteros; Ivan Cornejo; Xavi; Luis R Conriquez; Neton Vega; Óscar Maydon;
        DannyLux; Codiciado; Ariel Camacho y Los Plebes Del Rancho; Los Plebes del Rancho",
    ),
    (
        Style::Tropical,
        "
        Los Ángeles Azules; La Sonora Dinamita; La Sonora Santanera; Rigo Tovar; Selena;
        Carlos Vives; Los Askis; Grupo Cañaveral; Cañaveral; Margarita La Diosa De La Cumbia;
        Chico Che; Mi Banda El Mexicano; Caballo Dorado; Grupo Frontera; La Santa Cecilia;
        Celso Piña; Raymix",
    ),
    (
        Style::Reggaeton,
        "
        Bad Bunny; Daddy Yankee; Don Omar; J Balvin; KAROL G; Ozuna; Maluma; Rauw Alejandro;
        Wisin & Yandel; Nicky Jam; Feid; Anuel AA; Myke Towers; Arcángel; Zion & Lennox; Plan
        B; Farruko; Becky G; Tokischa; El Malilla; Bellakath; Yng Lvcas; Tego Calderón; Ivy
        Queen; Young Miko; Bizarrap",
    ),
    (
        Style::HipHop,
        "
        Kendrick Lamar; Eminem; Drake; 2Pac; The Notorious B.I.G.; Dr. Dre; Snoop Dogg;
        JAY-Z; Kanye West; Travis Scott; Tyler, The Creator; Cypress Hill; Cartel De Santa;
        Santa Fe Klan; Control Machete; Molotov; C-Kan; Doja Cat; Nicki Minaj; Cardi B; Megan
        Thee Stallion; Wu-Tang Clan; Epik High",
    ),
    (
        Style::Metal,
        "
        Metallica; Iron Maiden; Black Sabbath; Slayer; Megadeth; Pantera; Judas Priest;
        Slipknot; Rammstein; System Of A Down; Korn; Motörhead; Brujería; Mägo de Oz; Ángeles
        del Infierno; Transmetal; BABYMETAL; Ghost; Dream Theater; Sepultura",
    ),
    (
        Style::Rock,
        "
        Queen; The Beatles; The Rolling Stones; Led Zeppelin; Pink Floyd; AC/DC; Nirvana;
        Guns N' Roses; Red Hot Chili Peppers; Foo Fighters; Linkin Park; Radiohead; Arctic
        Monkeys; Caifanes; Jaguares; Maná; Café Tacvba; Soda Stereo; Gustavo Cerati; Héroes
        Del Silencio; Enanitos Verdes; El Tri; Hombres G; Zoé; Panteón Rococó; Los
        Prisioneros; Fobia; Café Quijano; KISS; Bon Jovi; Aerosmith; The Strokes; Muse; DAY6;
        ONE OK ROCK",
    ),
    (
        Style::Electronic,
        "
        Daft Punk; Avicii; David Guetta; Tiësto; Calvin Harris; Skrillex; deadmau5; The
        Chemical Brothers; The Prodigy; Kraftwerk; Swedish House Mafia; Martin Garrix;
        Marshmello; Armin van Buuren; Justice; Fred again..; Peggy Gou; 3BallMTY",
    ),
    (
        Style::Disco,
        "
        ABBA; Bee Gees; Donna Summer; Gloria Gaynor; Chic; KC & The Sunshine Band; Earth,
        Wind & Fire; Village People; Kool & The Gang; Boney M.",
    ),
    (
        Style::Jazz,
        "
        Miles Davis; John Coltrane; Louis Armstrong; Ella Fitzgerald; Duke Ellington; Billie
        Holiday; Nina Simone; Frank Sinatra; Dave Brubeck; Chet Baker; Norah Jones; Michael
        Bublé; Laufey",
    ),
    (
        Style::Classical,
        "
        Wolfgang Amadeus Mozart; Ludwig van Beethoven; Johann Sebastian Bach; Frédéric
        Chopin; Antonio Vivaldi; Pyotr Ilyich Tchaikovsky; Claude Debussy; Luciano Pavarotti;
        Andrea Bocelli; Yo-Yo Ma; Ludovico Einaudi; Hans Zimmer; José Pablo Moncayo",
    ),
    (
        Style::Reggae,
        "
        Bob Marley & The Wailers; Bob Marley; Peter Tosh; Jimmy Cliff; UB40; Los Cafres;
        Gondwana; Cultura Profética; Antidoping; Rastrillos; SOJA; Steel Pulse",
    ),
    (
        Style::Country,
        "
        Johnny Cash; Dolly Parton; Willie Nelson; Hank Williams; Garth Brooks; Shania Twain;
        Luke Combs; Morgan Wallen; Chris Stapleton; Zach Bryan; Kenny Rogers; John Denver",
    ),
    (
        Style::Jpop,
        "
        YOASOBI; Ado; Kenshi Yonezu; Hatsune Miku; Official HIGE DANdism; King Gnu; Aimer;
        Eve; Perfume; Utada; Hikaru Utada; Kyary Pamyu Pamyu; Creepy Nuts",
    ),
    (
        Style::Soul,
        "
        Aretha Franklin; Stevie Wonder; Marvin Gaye; Ray Charles; Otis Redding; Al Green;
        Alicia Keys; SZA; Frank Ocean; Beyoncé; Usher; The Weeknd; Daniel Caesar",
    ),
    (
        Style::Pop,
        "
        Taylor Swift; Lady Gaga; Madonna; Britney Spears; Katy Perry; Dua Lipa; Sabrina
        Carpenter; Olivia Rodrigo; Billie Eilish; Harry Styles; Bruno Mars; Ariana Grande;
        Shakira; Thalía; Paulina Rubio; Belinda; RBD; Timbiriche; Fey; Julieta Venegas;
        Natalia Lafourcade; Jesse & Joy; Ha*Ash; Chayanne; Ricky Martin",
    ),
    (
        Style::Bachata,
        "
        Aventura; Romeo Santos; Prince Royce; Monchy & Alexandra; Anthony Santos; Frank
        Reyes; Zacarías Ferreira; Raulín Rodríguez; Luis Vargas; Toby Love; Joe
        Veras; Yoskar Sarante",
    ),
    (
        Style::Blues,
        "
        B.B. King; Muddy Waters; Robert Johnson; Howlin' Wolf; John Lee Hooker; Stevie Ray
        Vaughan; Buddy Guy; Albert King; Etta James; Bessie Smith; Willie Dixon; Sonny Boy
        Williamson; Little Walter; Joe Bonamassa; Real De Catorce",
    ),
    (
        Style::Bollywood,
        "
        Arijit Singh; A.R. Rahman; Lata Mangeshkar; Kishore Kumar; Asha Bhosle; Shreya
        Ghoshal; Pritam; Sonu Nigam; Udit Narayan; Alka Yagnik; Neha Kakkar; Badshah; Daler
        Mehndi; Panjabi MC; Diljit Dosanjh; Mohammed Rafi; Vishal-Shekhar; Atif Aslam",
    ),
    (
        Style::Flamenco,
        "
        Camarón De La Isla; Paco De Lucía; Gipsy Kings; Diego El Cigala; Niña Pastori;
        Estrella Morente; Lola Flores; Tomatito; Vicente Amigo; José Mercé; Ketama; Los
        Chichos; Enrique Morente; Miguel Poveda; Chambao",
    ),
    (
        Style::Funk,
        "
        James Brown; Jamiroquai; Michael Jackson; Prince; Parliament; Funkadelic; Sly & The
        Family Stone; Rick James; The Isley Brothers; Zapp; Vulfpeck; Bootsy Collins;
        Los Amigos Invisibles; Tower Of Power",
    ),
    (
        Style::Kids,
        "
        Cri-Cri; Pinkfong; Cocomelon; The Wiggles; Super Simple Songs; Cepillín; Tatiana;
        Xuxa; Plaza Sésamo; Sesame Street; Raffi; La Granja De Zenón; El Reino Infantil;
        Cantoalegre; 31 Minutos; Los Patita De Perro; Barney; Parchís; Enrique Y Ana",
    ),
    (
        Style::Lofi,
        "
        Lofi Girl; Nujabes; ChilledCow; Jinsang; potsu; Kupla; Tomppabeats; bsd.u;
        SwuM; Philanthrope; Chillhop Music; Lofi Fruits Music",
    ),
    (
        Style::Merengue,
        "
        Juan Luis Guerra 4.40; Juan Luis Guerra; Elvis Crespo; Olga Tañón; Wilfrido Vargas;
        Los Hermanos Rosario; Sergio Vargas; Eddy Herrera; Oro Sólido; Grupo Manía; Johnny
        Ventura; Milly Quezada; Fulanito; Toño Rosario",
    ),
    (
        Style::Norteno,
        "
        Los Tigres Del Norte; Los Tucanes De Tijuana; Ramón Ayala; Ramón Ayala y Sus Bravos
        Del Norte; Los Cadetes De Linares; Intocable; Pesado; Bronco; Los Invasores De Nuevo
        León; Los Huracanes Del Norte; Los Relámpagos Del Norte; Conjunto Primavera;
        Los Rieleros Del Norte; Polo Urias; Eliseo Robles; Los Alegres De Terán; Flaco
        Jiménez; Voz De Mando",
    ),
    (
        Style::Punk,
        "
        Ramones; Sex Pistols; The Clash; Green Day; blink-182; The Offspring; Rancid; NOFX;
        Bad Religion; Misfits; Sum 41; Dead Kennedys; Black Flag; Social Distortion;
        Pennywise; Ska-P; La Polla Records; Eskorbuto; Massacre 68; Los
        Toreros Muertos; Crying Nut; No Brain; Dropkick Murphys",
    ),
    (
        Style::Salsa,
        "
        Celia Cruz; Marc Anthony; Rubén Blades; Willie Colón; Héctor Lavoe; Oscar D'León;
        Grupo Niche; Joe Arroyo; El Gran Combo De Puerto Rico; Fania All Stars; Frankie Ruiz;
        Eddie Santiago; Gilberto Santa Rosa; Víctor Manuelle; Jerry Rivera; La India; Los Van
        Van; Tito Puente; Ismael Rivera; Cheo Feliciano; Buena Vista Social Club; Fruko Y Sus
        Tesos",
    ),
    (
        Style::Samba,
        "
        Jorge Ben Jor; Zeca Pagodinho; Beth Carvalho; Alcione; Martinho Da Vila; Cartola;
        Ivete Sangalo; Daniela Mercury; Carlinhos Brown; Sérgio Mendes; Olodum; Elza Soares;
        Clara Nunes; Michel Teló; Só Pra Contrariar; Marisa Monte; Gilberto Gil; Caetano
        Veloso",
    ),
    (
        Style::Tango,
        "
        Carlos Gardel; Astor Piazzolla; Aníbal Troilo; Juan D'Arienzo; Osvaldo Pugliese;
        Roberto Goyeneche; Julio Sosa; Adriana Varela; Tita Merello; Francisco Canaro; Gotan
        Project; Bajofondo",
    ),
    (
        Style::Trot,
        "
        Lim Young Woong; 임영웅; Na Hoon-A; 나훈아; Nam Jin; 남진; Jang Yoon Jeong; 장윤정; Hong Jin
        Young; 홍진영; Song Ga In; 송가인; Young Tak; 영탁; Lee Chan Won; 이찬원; Tae Jin Ah; 태진아; Joo
        Hyun Mi; 주현미; Kim Yon Ja; 김연자; Park Hyun Bin; 박현빈; Epaksa",
    ),
];

fn known() -> impl Iterator<Item = (Style, &'static str)> {
    KNOWN.iter().flat_map(|(style, names)| names.split(';').map(|name| (*style, name.trim())))
}

/// Whether it is only one, although its name has several parts.
pub fn is_one_act(artist: &str) -> bool {
    let parts = artist_names(artist);
    artist.to_lowercase().contains("& the ") || known().any(|(_, name)| artist_names(name) == parts)
}

/// That of whoever sings.
pub fn style(heard: &Heard) -> Option<Style> {
    // LISA, of BLACKPINK, and LiSA, of anime, only differ in this
    if heard.artist == "LiSA" {
        return Some(Style::Jpop);
    }
    let singers = artist_names(&heard.artist);
    let is_singing = |name: &str| artist_names(name).iter().all(|name| singers.contains(name));
    let singer = known().find(|(_, name)| is_singing(name));
    singer.or_else(|| of_the_video(heard).filter(|_| heard.is_in_browser)).map(|(style, _)| style)
}

/// Videos are usually called "Artist - Title", and the channel can be "ArtistVEVO" or "Artist - Topic".
fn of_the_video(heard: &Heard) -> Option<(Style, &'static str)> {
    let title = heard.title.to_lowercase();
    let channel = artist_names(&heard.artist).concat();
    let is_in_title = |name: &str| {
        let rest = title.strip_prefix(&name.to_lowercase()).map(str::trim_start);
        rest.is_some_and(|rest| rest.starts_with(|next: char| !next.is_alphanumeric()))
    };
    let is_the_channel = |name: &str| {
        let rest = channel.strip_prefix(&artist_names(name).concat());
        matches!(rest, Some("vevo" | "topic" | "official" | "oficial"))
    };
    known().find(|(_, name)| is_in_title(name) || is_the_channel(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(title: &str, artist: &str, is_in_browser: bool) -> Option<Style> {
        style(&Heard { title: title.into(), artist: artist.into(), is_in_browser, song: None })
    }

    #[test]
    fn similar_but_different() {
        for (artist, expected) in [
            ("BTS", Style::KpopBoys),
            ("TWICE", Style::KpopGirls),
            ("TOMORROW X TOGETHER", Style::KpopBoys),
            ("Juan Gabriel, Alguien", Style::Showman),
            ("VALENTIN ELIZALDE", Style::Banda),
            ("José José", Style::Ballad),
            ("Vicente Fernandez", Style::Mariachi),
            ("B.B. King", Style::Blues),
            ("Green Day", Style::Punk),
            ("Los Tigres del Norte", Style::Norteno),
            ("임영웅", Style::Trot),
            ("LISA", Style::KpopGirls),
            ("LiSA", Style::Jpop),
        ] {
            assert_eq!(of("Title", artist, false), Some(expected), "{artist}");
        }
        assert_eq!(of("Queen - Title", "Together", false), None);
    }

    #[test]
    fn videos() {
        assert_eq!(of("TWICE \"FANCY\" M/V", "JYP Entertainment", true), Some(Style::KpopGirls));
        assert_eq!(of("Querida (En Vivo)", "JuanGabrielVEVO", true), Some(Style::Showman));
        assert_eq!(of("Enter Sandman", "Metallica - Topic", true), Some(Style::Metal));
        assert_eq!(of("Queens of the river", "Somebody", true), None);
    }

    /// Nothing is searched with a name without letters: it would be everybody's.
    #[test]
    fn all_have_a_name() {
        for (_, name) in known() {
            assert!(!artist_names(name).is_empty(), "{name}");
        }
    }
}
