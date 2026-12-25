//! Les noms des tableaux et de leurs objets, dans les langues du jeu. Le français est la clé : c'est le nom écrit dans
//! le fichier du tableau, qu'on peut donc réordonner sans rien changer ici.
//!
//! Une ligne par nom : `[fr, en, it, es, va, ga]`. Un nom vide prend l'anglais. Un « + » devant marque un pluriel dans
//! cette langue-là : « Le pop-corn arrive », mais « Las palomitas llegan ».
//!
//! Les dix objets du Petit Moulin ont les leurs dans `i18n.rs` (`ObjPommier`…).

use crate::i18n::Lang;

/// Le nom `fr` dans la langue `lang`, et s'il y est au pluriel (`pluriel` : en français).
pub fn dans(lang: Lang, fr: &'static str, pluriel: bool) -> (&'static str, bool) {
    if lang == Lang::Fr {
        return (fr, pluriel);
    }
    let Some(r) = NOMS.iter().find(|r| r[0] == fr) else { return (fr, pluriel) };
    let nom = if r[lang.index()].is_empty() { r[1] } else { r[lang.index()] };
    nom.strip_prefix('+').map_or((nom, false), |n| (n, true))
}

#[rustfmt::skip]
static NOMS: &[[&str; 6]] = &[
    // --- Le Petit Moulin
    ["Le Petit Moulin", "The Little Mill", "Il Piccolo Mulino", "El Molinito", "El Molí Xicotet", "An Muileann Beag"],

    // --- Le Goûter
    ["Le Goûter", "Teatime", "La Merenda", "La Merienda", "El Berenar", "Am Tae"],
    ["Le gâteau", "The cake", "La torta", "La tarta", "El pastís", "An cáca"],
    ["Le chat", "The cat", "Il gatto", "El gato", "El gat", "An cat"],
    ["La bouilloire", "The kettle", "Il bollitore", "El hervidor", "El bollidor", "An citeal"],
    ["Le grille-pain", "The toaster", "Il tostapane", "La tostadora", "La torradora", "An tóstaer"],
    ["Le chocolat chaud", "The hot chocolate", "La cioccolata calda", "El chocolate caliente", "El xocolate calent", "An tseacláid the"],
    ["Le cactus", "The cactus", "Il cactus", "El cactus", "El cactus", "An cachtas"],
    ["Le pain d'épice", "The gingerbread man", "L'omino di pan di zenzero", "El muñeco de jengibre", "El ninot de pa de gingebre", "An fear sinséir"],
    ["Le robot pâtissier", "The stand mixer", "L'impastatrice", "La batidora", "La batedora", "An meascthóir"],
    ["L'horloge à coucou", "The cuckoo clock", "L'orologio a cucù", "El reloj de cuco", "El rellotge de cucut", "An clog cuaiche"],
    ["La cuisinière", "The cooker", "La cucina a gas", "La cocina", "La cuina", "An cócaireán"],

    // --- La Plage
    ["La Plage", "The Beach", "La Spiaggia", "La Playa", "La Platja", "An Trá"],
    ["Le cornet de glace", "The ice-cream cone", "Il cono gelato", "El cucurucho", "El cucurutxo", "An cón uachtar reoite"],
    ["Le ballon", "The beach ball", "Il pallone da spiaggia", "La pelota de playa", "La pilota de platja", "An liathróid trá"],
    ["Le seau de plage", "The bucket", "Il secchiello", "El cubo de playa", "El poal de platja", "An buicéad"],
    ["La bouée", "The rubber ring", "La ciambella gonfiabile", "El flotador", "El flotador", ""],
    ["Le masque de plongée", "The diving mask", "La maschera da sub", "La máscara de buceo", "La màsquera de busseig", ""],
    ["Le crabe", "The crab", "Il granchio", "El cangrejo", "El cranc", "An portán"],
    ["La mouette", "The seagull", "Il gabbiano", "La gaviota", "La gavina", "An faoileán"],
    ["Le transat", "The deckchair", "La sdraio", "La tumbona", "La gandula", "An chathaoir dheice"],
    ["Le voilier", "The sailing boat", "La barca a vela", "El velero", "El veler", "An bád seoil"],
    ["Le château de sable", "The sandcastle", "Il castello di sabbia", "El castillo de arena", "El castell d'arena", "An caisleán gainimh"],

    // --- La Ferme
    ["La Ferme", "The Farm", "La Fattoria", "La Granja", "La Granja", "An Fheirm"],
    ["La citrouille", "The pumpkin", "La zucca", "La calabaza", "La carabassa", "An puimcín"],
    ["La brouette", "The wheelbarrow", "La carriola", "La carretilla", "El carretó", "An bara rotha"],
    ["Le coq", "The cockerel", "Il gallo", "El gallo", "El gall", "An coileach"],
    ["Le mouton", "The sheep", "La pecora", "La oveja", "L'ovella", "An chaora"],
    ["Le cochon", "The pig", "Il maiale", "El cerdo", "El porc", "An mhuc"],
    ["L'épouvantail", "The scarecrow", "Lo spaventapasseri", "El espantapájaros", "L'espantall", "An fear bréige"],
    ["Le puits", "The well", "Il pozzo", "El pozo", "El pou", "An tobar"],
    ["Le chien de berger", "The sheepdog", "Il cane pastore", "El perro pastor", "El gos d'atura", "An madra caorach"],
    ["La vache", "The cow", "La mucca", "La vaca", "La vaca", "An bhó"],
    ["Le tracteur", "The tractor", "Il trattore", "El tractor", "El tractor", "An tarracóir"],

    // --- Le Coffre à jouets
    ["Le Coffre à jouets", "The Toy Box", "Il Baule dei giocattoli", "El Baúl de los juguetes", "El Baül dels joguets", ""],
    ["Les cubes", "+The building blocks", "+I cubi", "+Los cubos", "+Els cubs", "+Na bloicíní"],
    ["Le yoyo", "The yo-yo", "Lo yo-yo", "El yoyó", "El io-io", ""],
    ["La toupie", "The spinning top", "La trottola", "La peonza", "La trompa", "An caiseal"],
    ["Le xylophone", "The xylophone", "Lo xilofono", "El xilófono", "El xilòfon", "An xileafón"],
    ["Les poupées russes", "+The Russian dolls", "+Le matrioske", "+Las muñecas rusas", "+Les matrioixques", ""],
    ["Le lapin en peluche", "The cuddly rabbit", "Il coniglio di peluche", "El conejo de peluche", "El conill de peluix", ""],
    ["Le diable à ressort", "The jack-in-the-box", "Il pupazzo a molla", "La caja sorpresa", "La caixa de ressort", ""],
    ["La marionnette", "The puppet", "La marionetta", "La marioneta", "La marioneta", "An puipéad"],
    ["Le cheval à bascule", "The rocking horse", "Il cavallo a dondolo", "El caballito balancín", "El cavall balancí", "An capall luascáin"],
    ["Le petit train", "The toy train", "Il trenino", "El trenecito", "El tren de joguet", "An traein bhréige"],

    // --- Le Bivouac
    ["Le Bivouac", "The Campsite", "Il Bivacco", "La Acampada", "L'Acampada", "An tIonad Campála"],
    ["La tente", "The tent", "La tenda", "La tienda de campaña", "La tenda de campanya", "An puball"],
    ["Le feu de camp", "The campfire", "Il falò", "La hoguera", "La foguera", "An tine champa"],
    ["La lune", "The moon", "La luna", "La luna", "La lluna", "An ghealach"],
    ["Le renard", "The fox", "La volpe", "El zorro", "La rabosa", "An sionnach"],
    ["Le sac à dos", "The backpack", "Lo zaino", "La mochila", "La motxilla", "An mála droma"],
    ["Le hibou", "The owl", "Il gufo", "El búho", "El mussol", "An t-ulchabhán"],
    ["La guitare", "The guitar", "La chitarra", "La guitarra", "La guitarra", "An giotár"],
    ["Le camping-car", "The camper van", "Il camper", "La autocaravana", "L'autocaravana", "An veain champála"],
    ["Le bocal à lucioles", "The firefly jar", "Il barattolo di lucciole", "El tarro de luciérnagas", "El pot de lluernes", ""],
    ["La lunette", "The telescope", "Il telescopio", "El telescopio", "El telescopi", "An teileascóp"],

    // --- Le Récif
    ["Le Récif", "The Reef", "La Barriera corallina", "El Arrecife", "L'Escull", "An Sceir"],
    ["La tortue", "The turtle", "La tartaruga", "La tortuga", "La tortuga", "An turtar"],
    ["L'étoile de mer", "The starfish", "La stella marina", "La estrella de mar", "L'estrela de mar", "An chrosóg mhara"],
    ["Le poisson-globe", "The pufferfish", "Il pesce palla", "El pez globo", "El peix globus", ""],
    ["Le coquillage", "The seashell", "La conchiglia", "La concha", "La petxina", "An sliogán"],
    ["L'hippocampe", "The seahorse", "Il cavalluccio marino", "El caballito de mar", "El cavallet de mar", "An capall mara"],
    ["La méduse", "The jellyfish", "La medusa", "La medusa", "La medusa", "An smugairle róin"],
    ["Le corail", "The coral", "Il corallo", "El coral", "El coral", "An coiréal"],
    ["L'ancre", "The anchor", "L'ancora", "El ancla", "L'àncora", "An t-ancaire"],
    ["La pieuvre", "The octopus", "Il polpo", "El pulpo", "El polp", "An t-ochtapas"],
    ["Le sous-marin", "The submarine", "Il sottomarino", "El submarino", "El submarí", "An fomhuireán"],

    // --- Le Sous-bois
    ["Le Sous-bois", "The Woodland", "Il Sottobosco", "El Sotobosque", "El Sotabosc", "An Choill"],
    ["Le gland", "The acorn", "La ghianda", "La bellota", "La bellota", "An dearcán"],
    ["La feuille d'érable", "The maple leaf", "La foglia d'acero", "La hoja de arce", "La fulla d'auró", "An duilleog mhailpe"],
    ["La pomme de pin", "The pine cone", "La pigna", "La piña", "La pinya", "An buaircín"],
    ["Le panier d'osier", "The wicker basket", "Il cesto di vimini", "La cesta de mimbre", "La cistella de vimen", "An ciseán caolaigh"],
    ["L'écureuil", "The squirrel", "Lo scoiattolo", "La ardilla", "L'esquirol", "An t-iora rua"],
    ["Le pivert", "The woodpecker", "Il picchio", "El pájaro carpintero", "El picacarrasques", "An cnagaire"],
    ["Le râteau", "The rake", "Il rastrello", "El rastrillo", "El rasclet", "An ráca"],
    ["La balançoire", "The swing", "L'altalena", "El columpio", "L'engrunsadora", "An luascán"],
    ["Le cerf", "The deer", "Il cervo", "El ciervo", "El cérvol", "An fia"],
    ["La cabane dans l'arbre", "The tree house", "La casa sull'albero", "La casa del árbol", "La caseta de l'arbre", "An teach crainn"],

    // --- L'Hiver au chalet
    ["L'Hiver au chalet", "Winter at the Chalet", "L'Inverno in baita", "El Invierno en la cabaña", "L'Hivern al xalet", ""],
    ["Les moufles", "+The mittens", "+Le muffole", "+Las manoplas", "+Les manyoples", "+Na miotóga"],
    ["La luge", "The sledge", "Lo slittino", "El trineo", "El trineu", "An carr sleamhnáin"],
    ["Les skis", "+The skis", "+Gli sci", "+Los esquís", "+Els esquís", "+Na scíonna"],
    ["Les patins à glace", "+The ice skates", "+I pattini da ghiaccio", "+Los patines de hielo", "+Els patins de gel", "+Na scátaí oighir"],
    ["Le rouge-gorge", "The robin", "Il pettirosso", "El petirrojo", "El pit-roig", "An spideog"],
    ["Le bonhomme de neige", "The snowman", "Il pupazzo di neve", "El muñeco de nieve", "El ninot de neu", "An fear sneachta"],
    ["La marmotte", "The marmot", "La marmotta", "La marmota", "La marmota", "An marmat"],
    ["Le sapin décoré", "The Christmas tree", "L'albero di Natale", "El árbol de Navidad", "L'arbre de Nadal", "An crann Nollag"],
    ["Le chasse-neige", "The snowplough", "Lo spazzaneve", "La quitanieves", "La llevaneu", "An céachta sneachta"],
    ["Le téléphérique", "The cable car", "La funivia", "El teleférico", "El telefèric", "An carr cábla"],

    // --- La Fête foraine
    ["La Fête foraine", "The Funfair", "Il Luna park", "La Feria", "La Fira", "An tAonach Siamsaíochta"],
    ["La pomme d'amour", "The toffee apple", "La mela caramellata", "La manzana de caramelo", "La poma de caramel", "An t-úll taifí"],
    ["La barbe à papa", "The candyfloss", "Lo zucchero filato", "El algodón de azúcar", "El cotó de sucre", "An flas candaí"],
    ["Le pop-corn", "The popcorn", "+I popcorn", "+Las palomitas", "+Les crispetes", "An grán rósta"],
    ["Le canard à pêcher", "The rubber duck", "La paperella di gomma", "El patito de goma", "L'aneguet de goma", ""],
    ["Le marteau de force", "The high striker", "Il martello della forza", "El martillo de fuerza", "El martell de força", ""],
    ["L'auto tamponneuse", "The bumper car", "La macchinina dell'autoscontro", "El coche de choque", "L'auto de xoc", "An tuairtcharr"],
    ["Le chapiteau", "The big top", "Il tendone", "La carpa", "La carpa", "An puball mór"],
    ["Le manège", "The merry-go-round", "La giostra", "El tiovivo", "+Els cavallets", "An t-áilleagán intreach"],
    ["Les montagnes russes", "The roller coaster", "+Le montagne russe", "La montaña rusa", "La muntanya russa", "An rollchóstóir"],
    ["La grande roue", "The big wheel", "La ruota panoramica", "La noria", "La nòria", "An roth mór"],

    // --- Le Port
    ["Le Port", "The Harbour", "Il Porto", "El Puerto", "El Port", "An Cuan"],
    ["La cloche de quai", "The harbour bell", "La campana del molo", "La campana del muelle", "La campana del moll", ""],
    ["La barre à roue", "The ship's wheel", "Il timone", "El timón", "La roda de timó", ""],
    ["Le casier à homard", "The lobster pot", "La nassa per astici", "La nasa de bogavantes", "La nansa", "An pota gliomach"],
    ["Le canot à rames", "The rowing boat", "La barca a remi", "El bote de remos", "La barca de rems", "An bád rámhaíochta"],
    ["Le pélican", "The pelican", "Il pellicano", "El pelícano", "El pelicà", "An peileacán"],
    ["La loutre", "The otter", "La lontra", "La nutria", "La llúdria", "An madra uisce"],
    ["Le scaphandre", "The diving suit", "Lo scafandro", "La escafandra", "L'escafandre", "An chulaith thumadóireachta"],
    ["Le phare", "The lighthouse", "Il faro", "El faro", "El far", "An teach solais"],
    ["La grue", "The crane", "La gru", "La grúa", "La grua", "An crann tógála"],
    ["Le chalutier", "The trawler", "Il peschereccio", "El pesquero", "El pesquer", "An trálaer"],

    // --- La Savane
    ["La Savane", "The Savannah", "La Savana", "La Sabana", "La Sabana", "An Sabhána"],
    ["Le suricate", "The meerkat", "Il suricato", "La suricata", "El suricata", "An míorchat"],
    ["Le flamant rose", "The flamingo", "Il fenicottero", "El flamenco", "El flamenc", "An lasairéan"],
    ["Le zèbre", "The zebra", "La zebra", "La cebra", "La zebra", "An séabra"],
    ["Le vautour", "The vulture", "L'avvoltoio", "El buitre", "El voltor", "An bultúr"],
    ["L'hippopotame", "The hippo", "L'ippopotamo", "El hipopótamo", "L'hipopòtam", "An dobhareach"],
    ["Le lion", "The lion", "Il leone", "El león", "El lleó", "An leon"],
    ["La girafe", "The giraffe", "La giraffa", "La jirafa", "La girafa", "An sioráf"],
    ["L'éléphant", "The elephant", "L'elefante", "El elefante", "L'elefant", "An eilifint"],
    ["Le baobab", "The baobab", "Il baobab", "El baobab", "El baobab", ""],
    ["La jeep", "The jeep", "La jeep", "El todoterreno", "El tot terreny", "An jíp"],

    // --- Le Kiosque à musique
    ["Le Kiosque à musique", "The Bandstand", "Il Chiosco della musica", "El Quiosco de música", "El Quiosc de música", "An tArdán Banna Ceoil"],
    ["Les maracas", "+The maracas", "+Le maracas", "+Las maracas", "+Les maraques", "+Na maracaí"],
    ["La flûte de pan", "+The pan pipes", "Il flauto di Pan", "La flauta de Pan", "La flauta de Pan", ""],
    ["Le métronome", "The metronome", "Il metronomo", "El metrónomo", "El metrònom", "An méadranóm"],
    ["La trompette", "The trumpet", "La tromba", "La trompeta", "La trompeta", "An trumpa"],
    ["L'accordéon", "The accordion", "La fisarmonica", "El acordeón", "L'acordió", "An cairdín"],
    ["Le saxophone", "The saxophone", "Il sassofono", "El saxofón", "El saxòfon", "An sacsafón"],
    ["Le gramophone", "The gramophone", "Il grammofono", "El gramófono", "El gramòfon", "An gramafón"],
    ["La harpe", "The harp", "L'arpa", "El arpa", "L'arpa", "An chláirseach"],
    ["La batterie", "The drum kit", "La batteria", "La batería", "La bateria", "An fhoireann drumaí"],
    ["Le piano", "The piano", "Il pianoforte", "El piano", "El piano", "An pianó"],

    // --- Les Toits de la ville
    ["Les Toits de la ville", "The City Rooftops", "I Tetti della città", "Los Tejados de la ciudad", "Les Teulades de la ciutat", ""],
    ["Le pigeon", "The pigeon", "Il piccione", "La paloma", "El colom", "An colúr"],
    ["Le réverbère", "The street lamp", "Il lampione", "La farola", "El fanal", "An solas sráide"],
    ["La boîte aux lettres", "The postbox", "La buca delle lettere", "El buzón", "La bústia", "An bosca poist"],
    ["Le scooter", "The scooter", "Lo scooter", "El escúter", "L'escúter", "An scútar"],
    ["La cabine téléphonique", "The phone box", "La cabina telefonica", "La cabina telefónica", "La cabina telefònica", "An bosca teileafóin"],
    ["Le taxi", "The taxi", "Il taxi", "El taxi", "El taxi", "An tacsaí"],
    ["Le kiosque à journaux", "The newsstand", "L'edicola", "El quiosco", "El quiosc", "An seastán nuachtán"],
    ["Le clocher", "The bell tower", "Il campanile", "El campanario", "El campanar", "An cloigtheach"],
    ["Le tramway", "The tram", "Il tram", "El tranvía", "El tramvia", "An tram"],
    ["La montgolfière", "The hot-air balloon", "La mongolfiera", "El globo aerostático", "El globus aerostàtic", "An balún aer te"],

    // --- La Banquise
    ["La Banquise", "The Arctic Ice", "La Banchisa", "La Banquisa", "La Banquisa", ""],
    ["Le pingouin", "The penguin", "Il pinguino", "El pingüino", "El pingüí", "An phiongain"],
    ["L'anorak", "The anorak", "La giacca a vento", "El anorak", "L'anorac", "An t-anorac"],
    ["La canne à pêche", "The fishing rod", "La canna da pesca", "La caña de pescar", "La canya de pescar", "An tslat iascaigh"],
    ["Le morse", "The walrus", "Il tricheco", "La morsa", "La morsa", "An rosualt"],
    ["Le narval", "The narwhal", "Il narvalo", "El narval", "El narval", "An narbhal"],
    ["L'iceberg", "The iceberg", "L'iceberg", "El iceberg", "L'iceberg", "An cnoc oighir"],
    ["L'igloo", "The igloo", "L'iglù", "El iglú", "L'iglú", "An t-íoglú"],
    ["L'ours polaire", "The polar bear", "L'orso polare", "El oso polar", "L'os polar", "An béar bán"],
    ["La motoneige", "The snowmobile", "La motoslitta", "La moto de nieve", "La moto de neu", "An mótar sneachta"],
    ["La station polaire", "The polar station", "La stazione polare", "La estación polar", "L'estació polar", "An stáisiún polach"],

    // --- L'Île aux pirates
    ["L'Île aux pirates", "Pirate Island", "L'Isola dei pirati", "La Isla de los piratas", "L'Illa dels pirates", ""],
    ["La noix de coco", "The coconut", "La noce di cocco", "El coco", "El coco", "An cnó cócó"],
    ["Le tricorne", "The tricorn hat", "Il tricorno", "El tricornio", "El tricorn", "An hata trí bheann"],
    ["Le crochet de capitaine", "The captain's hook", "L'uncino del capitano", "El garfio del capitán", "El garfi del capità", ""],
    ["Le tonneau", "The barrel", "Il barile", "El barril", "El barril", "An bairille"],
    ["La carte au trésor", "The treasure map", "La mappa del tesoro", "El mapa del tesoro", "El mapa del tresor", ""],
    ["Le perroquet", "The parrot", "Il pappagallo", "El loro", "El lloro", "An phearóid"],
    ["Le requin", "The shark", "Lo squalo", "El tiburón", "El tauró", "An siorc"],
    ["Le canon", "The cannon", "Il cannone", "El cañón", "El canó", "An gunna mór"],
    ["Le coffre au trésor", "The treasure chest", "Il forziere", "El cofre del tesoro", "El cofre del tresor", ""],
    ["Le galion", "The galleon", "Il galeone", "El galeón", "El galió", "An gaileon"],

    // --- La Jungle perdue
    ["La Jungle perdue", "The Lost Jungle", "La Giungla perduta", "La Selva perdida", "La Selva perduda", "An Dufair Chaillte"],
    ["Le papillon", "The butterfly", "La farfalla", "La mariposa", "La palometa", "An féileacán"],
    ["Le caméléon", "The chameleon", "Il camaleonte", "El camaleón", "El camaleó", "An caimileon"],
    ["Le paresseux", "The sloth", "Il bradipo", "El perezoso", "El peresós", "An spadán"],
    ["La plante carnivore", "The carnivorous plant", "La pianta carnivora", "La planta carnívora", "La planta carnívora", "An planda feoiliteach"],
    ["Le paon", "The peacock", "Il pavone", "El pavo real", "El paó", "An phéacóg"],
    ["Le crocodile", "The crocodile", "Il coccodrillo", "El cocodrilo", "El cocodril", "An crogall"],
    ["Le tigre", "The tiger", "La tigre", "El tigre", "El tigre", "An tíogar"],
    ["Le gorille", "The gorilla", "Il gorilla", "El gorila", "El goril·la", "An goraille"],
    ["Le totem", "The totem pole", "Il totem", "El tótem", "El tòtem", "An cuaille tótaim"],
    ["Le temple", "The temple", "Il tempio", "El templo", "El temple", "An teampall"],

    // --- Le Château fort
    ["Le Château fort", "The Castle", "Il Castello", "El Castillo", "El Castell", "An Caisleán"],
    ["La couronne", "The crown", "La corona", "La corona", "La corona", "An choróin"],
    ["Le bouclier", "The shield", "Lo scudo", "El escudo", "L'escut", "An sciath"],
    ["L'épée dans la pierre", "The sword in the stone", "La spada nella roccia", "La espada en la piedra", "L'espasa en la pedra", ""],
    ["L'étendard", "The banner", "Lo stendardo", "El estandarte", "L'estandard", "An meirge"],
    ["Le trône", "The throne", "Il trono", "El trono", "El tron", "An ríchathaoir"],
    ["L'armure", "The suit of armour", "L'armatura", "La armadura", "L'armadura", "An chulaith armúrtha"],
    ["La licorne", "The unicorn", "L'unicorno", "El unicornio", "L'unicorn", "An t-aonbheannach"],
    ["La catapulte", "The catapult", "La catapulta", "La catapulta", "La catapulta", "An catapalt"],
    ["Le donjon", "The keep", "Il torrione", "El torreón", "La torre de l'homenatge", "An daingean"],
    ["Le dragon", "The dragon", "Il drago", "El dragón", "El drac", "An dragan"],

    // --- L'Antre de la sorcière
    ["L'Antre de la sorcière", "The Witch's Lair", "L'Antro della strega", "La Guarida de la bruja", "El Cau de la bruixa", ""],
    ["Le chapeau pointu", "The pointed hat", "Il cappello a punta", "El sombrero puntiagudo", "El capell punxegut", "An hata biorach"],
    ["La chauve-souris", "The bat", "Il pipistrello", "El murciélago", "La rata penada", "An ialtóg"],
    ["L'araignée", "The spider", "Il ragno", "La araña", "L'aranya", "An damhán alla"],
    ["Le crapaud", "The toad", "Il rospo", "El sapo", "El gripau", "An bhuaf"],
    ["Le grimoire", "The spell book", "Il libro degli incantesimi", "El libro de hechizos", "El llibre d'encanteris", ""],
    ["Le corbeau", "The raven", "Il corvo", "El cuervo", "El corb", "An fiach dubh"],
    ["Le balai volant", "The flying broomstick", "La scopa volante", "La escoba voladora", "La granera voladora", ""],
    ["La boule de cristal", "The crystal ball", "La sfera di cristallo", "La bola de cristal", "La bola de cristall", "An liathróid chriostail"],
    ["L'alambic", "The still", "L'alambicco", "El alambique", "L'alambí", "An stil"],
    ["Le chaudron", "The cauldron", "Il calderone", "El caldero", "El calder", "An coire"],

    // --- Les Machines volantes
    ["Les Machines volantes", "The Flying Machines", "Le Macchine volanti", "Las Máquinas voladoras", "Les Màquines voladores", ""],
    ["Les jumelles", "+The binoculars", "Il binocolo", "+Los prismáticos", "+Els prismàtics", "+Na déshúiligh"],
    ["La valise", "The suitcase", "La valigia", "La maleta", "La maleta", "An cás"],
    ["Le casque d'aviateur", "The aviator's helmet", "Il casco da aviatore", "El casco de aviador", "El casc d'aviador", ""],
    ["La manche à air", "The windsock", "La manica a vento", "La manga catavientos", "La mànega de vent", "An cochall gaoithe"],
    ["Le parachute", "The parachute", "Il paracadute", "El paracaídas", "El paracaigudes", "An paraisiút"],
    ["Le deltaplane", "The hang-glider", "Il deltaplano", "El ala delta", "L'ala delta", "An faoileoir foluana"],
    ["L'oiseau mécanique", "The mechanical bird", "L'uccello meccanico", "El pájaro mecánico", "L'ocell mecànic", "An t-éan meicniúil"],
    ["L'hélicoptère", "The helicopter", "L'elicottero", "El helicóptero", "L'helicòpter", "An héileacaptar"],
    ["Le biplan", "The biplane", "Il biplano", "El biplano", "El biplà", "An déphlána"],
    ["Le dirigeable", "The airship", "Il dirigibile", "El dirigible", "El dirigible", "An aerlong"],
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tableaux::{Scene, TABLEAUX};

    fn scenes() -> impl Iterator<Item = &'static Scene> {
        TABLEAUX.iter().flatten().copied()
    }

    /// Les noms à traduire : les titres, et les objets de tous les tableaux sauf Le Petit Moulin.
    fn attendus() -> Vec<&'static str> {
        let objets = scenes().skip(1).flat_map(|s| s.objets.iter().map(|o| o.nom));
        scenes().map(|s| s.nom).chain(objets).collect()
    }

    /// Aucun nom ne reste en français dans une autre langue, et aucune ligne ne sert plus.
    #[test]
    fn chaque_nom_est_traduit() {
        let (mut a, mut b) = (attendus(), NOMS.iter().map(|r| r[0]).collect::<Vec<_>>());
        a.sort_unstable();
        b.sort_unstable();
        assert_eq!(a, b);
        for r in NOMS {
            // (L'irlandais seul peut attendre un natif : il prend l'anglais.)
            assert!(r[..5].iter().all(|n| !n.is_empty()), "{}", r[0]);
        }
    }

    /// Le « + » suit l'article, là où l'article dit le nombre.
    #[test]
    fn le_pluriel_suit_l_article() {
        let articles: [(Lang, &[&str]); 4] = [
            (Lang::It, &["I ", "Gli ", "Le "]),
            (Lang::Es, &["Los ", "Las "]),
            (Lang::Va, &["Els ", "Les "]),
            (Lang::Ga, &["Na "]),
        ];
        let titres: Vec<&str> = scenes().map(|s| s.nom).collect();
        for r in NOMS.iter().filter(|r| !titres.contains(&r[0])) {
            for (lang, a) in articles.iter().filter(|(l, _)| !r[l.index()].is_empty()) {
                let (nom, pluriel) = dans(*lang, r[0], false);
                assert_eq!(pluriel, a.iter().any(|a| nom.starts_with(a)), "{nom}");
            }
        }
    }

    /// Dans aucune langue deux objets ne portent le même nom.
    #[test]
    fn pas_deux_fois_le_meme_nom() {
        for lang in Lang::ALL {
            let mut noms: Vec<&str> = NOMS.iter().map(|r| dans(lang, r[0], false).0).collect();
            let n = noms.len();
            noms.sort_unstable();
            noms.dedup();
            assert_eq!(noms.len(), n, "{lang:?}");
        }
    }
}
