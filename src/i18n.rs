//! Traductions : français, anglais, italien, castillan, valencien, irlandais.
//!
//! Une ligne par texte : `Clé => [fr, en, it, es, va, ga]`. Un texte vide prend l'anglais. `{}` marque un
//! nombre ou un mot à insérer (voir [`fill`]).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Fr,
    En,
    It,
    Es,
    Va,
    Ga,
}

impl Lang {
    pub const ALL: [Lang; 6] = [Lang::Fr, Lang::En, Lang::It, Lang::Es, Lang::Va, Lang::Ga];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn code(self) -> &'static str {
        ["fr", "en", "it", "es", "va", "ga"][self.index()]
    }

    /// Nom de la langue, dans la langue elle-même.
    pub fn name(self) -> &'static str {
        ["Français", "English", "Italiano", "Castellano", "Valencià", "Gaeilge"][self.index()]
    }

    /// Reconnaît un code de langue (« fr-FR », « ca-ES-valencia », « ga »…).
    pub fn from_code(code: &str) -> Option<Lang> {
        let c = code.trim().to_ascii_lowercase().replace('_', "-");
        if c.is_empty() {
            return None;
        }
        if c.starts_with("va") || c.starts_with("ca") {
            return Some(Lang::Va);
        }
        match c.split('-').next().unwrap_or("") {
            "fr" => Some(Lang::Fr),
            "en" => Some(Lang::En),
            "it" => Some(Lang::It),
            "es" | "gl" | "eu" => Some(Lang::Es),
            "ga" => Some(Lang::Ga),
            _ => None,
        }
    }
}

/// Remplace chaque `{}` par l'argument suivant.
pub fn fill(pattern: &str, args: &[&str]) -> String {
    let mut out = String::with_capacity(pattern.len() + 8);
    let mut rest = pattern;
    let mut i = 0;
    while let Some(pos) = rest.find("{}") {
        out.push_str(&rest[..pos]);
        out.push_str(args.get(i).copied().unwrap_or(""));
        i += 1;
        rest = &rest[pos + 2..];
    }
    out.push_str(rest);
    out
}

macro_rules! table {
    ($($k:ident => [$fr:expr, $en:expr, $it:expr, $es:expr, $va:expr, $ga:expr $(,)?]),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum T { $($k),* }

        impl T {
            pub const ALL: &'static [T] = &[$(T::$k),*];
        }

        fn row(t: T) -> [&'static str; 6] {
            match t { $(T::$k => [$fr, $en, $it, $es, $va, $ga]),* }
        }
    };
}

pub fn tr(lang: Lang, t: T) -> &'static str {
    let r = row(t);
    let s = r[lang.index()];
    if s.is_empty() {
        r[1]
    } else {
        s
    }
}

table! {
    // --- Titre et menus -------------------------------------------------------------------------
    GameName => ["Notoca", "Notoca", "Notoca", "Notoca", "Notoca", "Notoca"],
    Tagline => ["Une par ligne, une par colonne, une par région. Et jamais collées.", "One per row, one per column, one per region. And never touching.", "Uno per riga, uno per colonna, uno per regione. E mai a contatto.", "Una por fila, una por columna, una por región. Y nunca se tocan.", "Una per fila, una per columna, una per regió. I sense tocar-se mai.", "Ceann i ngach ró, ceann i ngach colún, ceann i ngach réigiún. Agus gan teagmháil choíche."],
    Play => ["Jouer", "Play", "Gioca", "Jugar", "Jugar", "Imir"],
    Continue => ["Continuer", "Continue", "Continua", "Continuar", "Continuar", "Lean ar aghaidh"],
    Campaign => ["Campagne", "Campaign", "Campagna", "Campaña", "Campanya", "Feachtas"],
    Daily => ["Défi du jour", "Daily challenge", "Sfida del giorno", "Reto del día", "Repte del dia", "Dúshlán an lae"],
    Chrono => ["Chrono", "Time attack", "Contro il tempo", "Contrarreloj", "Contrarellotge", "Triail ama"],
    Universes => ["Univers", "Worlds", "Mondi", "Mundos", "Mons", "Domhain"],
    // Le bouton de l'accueil qui ouvre la Vitrine (demande du propriétaire, 6/12/2026 : « Univers » y était aussi
    // le nom du premier onglet). Même mot que « Récompense du Chrono » dans chaque langue.
    Rewards => ["Récompenses", "Rewards", "Premi", "Premios", "Premis", "Duaiseanna"],
    Settings => ["Réglages", "Settings", "Impostazioni", "Ajustes", "Ajustos", "Socruithe"],
    Back => ["Retour", "Back", "Indietro", "Volver", "Tornar", "Ar ais"],
    Language => ["Langue", "Language", "Lingua", "Idioma", "Llengua", "Teanga"],
    Sound => ["Son", "Sound", "Suono", "Sonido", "So", "Fuaim"],
    VolEffects => ["Effets sonores", "Sound effects", "Effetti sonori", "Efectos de sonido", "Efectes de so", "Maisíochtaí fuaime"],
    AutoCross => ["Croix automatiques", "Automatic crosses", "Croci automatiche", "Cruces automáticas", "Creus automàtiques", "Crosa uathoibríocha"],
    AutoCrossDesc => ["Une pièce posée barre ce qu'elle exclut.", "A placed piece crosses out what it rules out.", "Ogni pezzo posato segna le caselle escluse.", "Al colocar una pieza, se tacha lo que descarta.", "En posar una peça, es ratlla el que descarta.", "Cuireann píosa crosa ar a gcuireann sé as an áireamh."],
    TutoFirst => ["Touche une case : une croix, « pas de hérisson ici ». Touche-la deux fois, vite : un hérisson. Pose le dernier !", "Tap a cell: a cross, “no hedgehog here”. Tap it twice, quickly: a hedgehog. Place the last one!", "Tocca una casella: una croce, «qui niente riccio». Toccala due volte, in fretta: un riccio. Metti l'ultimo!", "Toca una casilla: una cruz, «aquí no hay erizo». Tócala dos veces, rápido: un erizo. ¡Pon el último!", "Toca una casella: una creu, «ací no hi ha cap eriçó». Toca-la dues voltes, de pressa: un eriçó. Posa l'últim!", "Tapáil cearnóg: cros, “níl gráinneog anseo”. Tapáil faoi dhó í, go tapa: gráinneog. Cuir an ceann deiridh!"],
    TutoRow => ["Un seul hérisson par ligne. Barre les autres cases de sa ligne (tu peux glisser le doigt).", "Only one hedgehog per row. Cross out the other cells of its row (you can drag your finger).", "Un solo riccio per riga. Metti una croce sulle altre caselle della sua riga (puoi trascinare il dito).", "Un solo erizo por fila. Tacha las demás casillas de su fila (puedes deslizar el dedo).", "Un sol eriçó per fila. Ratlla les altres caselles de la seua fila (pots arrossegar el dit).", "Gráinneog amháin i ngach ró. Cuir cros ar chearnóga eile a ró (is féidir do mhéar a tharraingt)."],
    TutoCol => ["Un seul hérisson par colonne. Barre les autres cases de sa colonne.", "Only one hedgehog per column. Cross out the other cells of its column.", "Un solo riccio per colonna. Metti una croce sulle altre caselle della sua colonna.", "Un solo erizo por columna. Tacha las demás casillas de su columna.", "Un sol eriçó per columna. Ratlla les altres caselles de la seua columna.", "Gráinneog amháin i ngach colún. Cuir cros ar chearnóga eile a colúin."],
    TutoTouch => ["Deux hérissons ne se touchent jamais, même par un coin. Barre les cases tout autour.", "Two hedgehogs never touch, not even at a corner. Cross out the cells all around.", "Due ricci non si toccano mai, nemmeno per un angolo. Metti una croce sulle caselle intorno.", "Dos erizos nunca se tocan, ni siquiera por una esquina. Tacha las casillas de alrededor.", "Dos eriçons no es toquen mai, ni tan sols per un cantó. Ratlla les caselles del voltant.", "Ní bhíonn dhá ghráinneog i dteagmháil, fiú ag cúinne. Cuir cros ar na cearnóga máguaird."],
    TutoRegion => ["Un seul hérisson par couleur. Barre les autres cases de sa couleur.", "Only one hedgehog per colour. Cross out the other cells of its colour.", "Un solo riccio per colore. Metti una croce sulle altre caselle del suo colore.", "Un solo erizo por color. Tacha las demás casillas de su color.", "Un sol eriçó per color. Ratlla les altres caselles del seu color.", "Gráinneog amháin i ngach dath. Cuir cros ar chearnóga eile a datha."],
    TutoLast => ["Cette couleur n'a plus qu'une case libre : son hérisson est forcément là. Pose-le !", "This colour has only one free cell left: its hedgehog must be there. Place it!", "A questo colore resta una sola casella libera: il suo riccio è per forza lì. Mettilo!", "A este color solo le queda una casilla libre: su erizo tiene que estar ahí. ¡Ponlo!", "A este color només li queda una casella lliure: el seu eriçó ha d'estar allí. Posa'l!", "Níl ach cearnóg shaor amháin fágtha ag an dath seo: is ansin atá a ghráinneog. Cuir síos í!"],
    TutoConfined => ["Cette couleur tient dans une seule ligne : son hérisson est sur cette ligne. Barre le reste de la ligne.", "This colour fits in a single row: its hedgehog is on that row. Cross out the rest of the row.", "Questo colore sta in una sola riga: il suo riccio è su quella riga. Metti una croce sul resto della riga.", "Este color cabe en una sola fila: su erizo está en esa fila. Tacha el resto de la fila.", "Este color cap en una sola fila: el seu eriçó està en eixa fila. Ratlla la resta de la fila.", "Tá an dath seo ar fad i ró amháin: tá a ghráinneog sa ró sin. Cuir cros ar an gcuid eile den ró."],
    TutoAlone => ["À toi : une grille entière. Un par ligne, un par colonne, un par couleur, jamais collés.", "Your turn: a whole grid. One per row, one per column, one per colour, never touching.", "Tocca a te: una griglia intera. Uno per riga, uno per colonna, uno per colore, mai a contatto.", "Te toca: un tablero entero. Uno por fila, uno por columna, uno por color, sin tocarse nunca.", "Et toca: una graella sencera. Un per fila, un per columna, un per color, sense tocar-se mai.", "Do sheal: greille iomlán. Ceann i ngach ró, i ngach colún, i ngach dath, gan teagmháil riamh."],
    TutoFinal => ["Dernière grille : cherche une couleur qui tient dans une seule ligne ou une seule colonne.", "Last grid: look for a colour that fits in a single row or a single column.", "Ultima griglia: cerca un colore che sta in una sola riga o in una sola colonna.", "Último tablero: busca un color que quepa en una sola fila o una sola columna.", "Última graella: busca un color que càpia en una sola fila o una sola columna.", "An ghreille dheireanach: cuardaigh dath atá ar fad i ró amháin nó i gcolún amháin."],
    DatesToCelebrate => ["Dates à fêter", "Dates to celebrate", "Date da festeggiare", "Fechas para celebrar", "Dates per a celebrar", "Dátaí le ceiliúradh"],
    DatesDesc => ["Un anniversaire, un souvenir : ce jour-là, le jeu fait la fête. Tes dates restent sur ce téléphone.", "A birthday, a memory: on that day, the game celebrates. Your dates stay on this phone.", "Un compleanno, un ricordo: quel giorno il gioco fa festa. Le tue date restano su questo telefono.", "Un cumpleaños, un recuerdo: ese día, el juego lo celebra. Tus fechas se quedan en este teléfono.", "Un aniversari, un record: eixe dia, el joc està de festa. Les teues dates es queden en este telèfon.", "Breithlá, cuimhne: an lá sin, bíonn ceiliúradh sa chluiche. Fanann do dhátaí ar an bhfón seo."],
    GiftSend => ["Offrir en code", "Gift as a code", "Regala con un codice", "Regalar con un código", "Regalar amb un codi", "Tabhair mar chód"],
    GiftPrompt => ["Colle ici le code cadeau :", "Paste the gift code here:", "Incolla qui il codice regalo:", "Pega aquí el código de regalo:", "Apega ací el codi de regal:", "Greamaigh an cód bronntanais anseo:"],
    GiftAdded => ["Date ajoutée !", "Date added!", "Data aggiunta!", "¡Fecha añadida!", "Data afegida!", "Dáta curtha leis!"],
    Postcard => ["Carte postale", "Postcard", "Cartolina", "Postal", "Postal", "Cárta poist"],
    NewUniverse => ["Nouvel univers", "New world", "Nuovo mondo", "Nuevo mundo", "Nou món", "Domhan nua"],
    NewPiece => ["Nouveau personnage", "New character", "Nuovo personaggio", "Nuevo personaje", "Nou personatge", "Carachtar nua"],
    NewSeason => ["Nouvelle saison", "New season", "Nuova stagione", "Nueva estación", "Nova estació", "Séasúr nua"],
    NewEffect => ["Nouvel effet de victoire", "New victory effect", "Nuovo effetto di vittoria", "Nuevo efecto de victoria", "Nou efecte de victòria", "Éifeacht bhua nua"],
    NewSparkles => ["Nouvel effet de pose", "New placement effect", "Nuovo effetto di posa", "Nuevo efecto al colocar", "Nou efecte en posar", "Drithlí nua"],
    NewFrame => ["Nouveau cadre", "New frame", "Nuova cornice", "Nuevo marco", "Nou marc", "Fráma nua"],
    NewChronoReward => ["Récompense du Chrono", "Time attack reward", "Premio di Contro il tempo", "Premio de Contrarreloj", "Premi de Contrarellotge", "Duais na trialach ama"],
    TapOnce => ["Un seul toucher enlève une croix.", "One tap removes a cross.", "Un solo tocco toglie una croce.", "Un solo toque quita una cruz.", "Un sol toc lleva una creu.", "Baineann tapáil amháin cros."],
    TapTwice => ["Pour poser une pièce, touche deux fois, vite.", "To place a piece, tap twice, quickly.", "Per posare un pezzo, tocca due volte, in fretta.", "Para colocar una pieza, toca dos veces, rápido.", "Per a posar una peça, toca dues voltes, de pressa.", "Chun píosa a chur, tapáil faoi dhó, go tapa."],
    VitrineFree => ["Tout se gagne en jouant. Rien ne s'achète.", "Everything is earned by playing. Nothing is for sale.", "Tutto si vince giocando. Niente si compra.", "Todo se gana jugando. Nada se compra.", "Tot es guanya jugant. Res no es compra.", "Buaitear gach rud ag imirt. Níl aon rud ar díol."],
    HowSentier => ["{} étoiles sur le Sentier", "{} stars on the Trail", "{} stelle sul Sentiero", "{} estrellas en el Sendero", "{} estreles en la Sendera", "{} réalta ar an gCosán"],
    HowPatina => ["Gagne {} grilles dans cet univers", "Win {} grids in this world", "Vinci {} griglie in questo mondo", "Gana {} tableros en este mundo", "Guanya {} graelles en este món", "Greillí le buachan sa domhan seo: {}"],
    HowChrono => ["Franchis le palier {} du Chrono", "Clear step {} in Time attack", "Supera il gradino {} di Contro il tempo", "Supera el peldaño {} de Contrarreloj", "Supera el graó {} de Contrarellotge", "Bain amach céim {} sa Triail ama"],
    HowPlay => ["Se gagne en jouant", "Earned by playing", "Si vince giocando", "Se gana jugando", "Es guanya jugant", "Buaitear é ag imirt"],
    NewMusic => ["Nouvelle musique", "New music", "Nuova musica", "Nueva música", "Nova música", "Ceol nua"],
    NewSound => ["Nouveau son", "New sound", "Nuovo suono", "Nuevo sonido", "Nou so", "Fuaim nua"],
    VolAmbient => ["Musique", "Music", "Musica", "Música", "Música", "Ceol"],
    NewBadge => ["Nouvel insigne", "New badge", "Nuovo distintivo", "Nueva insignia", "Nova insígnia", "Suaitheantas nua"],
    DailyRedo => ["Refaire", "Play again", "Rigioca", "Repetir", "Tornar a jugar", "Imir arís"],
    RedoBest => ["Refait : {}", "Replayed: {}", "Rigiocata: {}", "Repetido: {}", "Repetit: {}", "Athimirt: {}"],
    WeekDays => ["L M M J V S D", "M T W T F S S", "L M M G V S D", "L M X J V S D", "Dl Dt Dc Dj Dv Ds Dg", "L M C D A S D"],
    LiveCalendar => ["Calendrier vivant", "Living calendar", "Calendario vivo", "Calendario vivo", "Calendari viu", "Féilire beo"],
    LiveCalendarDesc => ["Certains jours de l'année, le jeu se décore.", "On some days of the year, the game dresses up.", "In certi giorni dell'anno, il gioco si veste a festa.", "Algunos días del año, el juego se engalana.", "Alguns dies de l'any, el joc s'engalana.", "Ar laethanta áirithe den bhliain, maisítear an cluiche."],
    AutoNoStars => ["Croix automatiques : pas d'étoiles, records à part.", "Automatic crosses: no stars, separate records.", "Croci automatiche: niente stelle, record a parte.", "Cruces automáticas: sin estrellas, récords aparte.", "Creus automàtiques: sense estreles, rècords a banda.", "Crosa uathoibríocha: gan réaltaí, curiarrachtaí ar leith."],
    ShowTimer => ["Chrono visible", "Show the timer", "Mostra il cronometro", "Mostrar el cronómetro", "Mostrar el cronòmetre", "Taispeáin an t-amadóir"],
    Patterns => ["Motifs dans les régions", "Patterns in regions", "Motivi nelle regioni", "Motivos en las regiones", "Motius en les regions", "Patrúin sna réigiúin"],
    PatternLow => ["discrets", "subtle", "discreti", "discretos", "discrets", "éadrom"],
    PatternMid => ["standard", "standard", "standard", "estándar", "estàndard", "caighdeánach"],
    PatternHigh => ["forts", "strong", "marcati", "marcados", "marcats", "láidir"],
    PatternsDesc => ["Pour distinguer les régions sans les couleurs.", "To tell regions apart without colours.", "Per distinguere le regioni senza i colori.", "Para distinguir las regiones sin los colores.", "Per a distingir les regions sense els colors.", "Chun na réigiúin a aithint óna chéile gan dathanna."],
    On => ["oui", "on", "sì", "sí", "sí", "air"],
    Off => ["non", "off", "no", "no", "no", "as"],
    Tutorial => ["Tutoriel", "Tutorial", "Tutorial", "Tutorial", "Tutorial", "Treoir"],
    Credits => ["Crédits", "Credits", "Crediti", "Créditos", "Crèdits", "Creidiúintí"],
    Dedication => ["Pour Marie, Gilles et Lucie.", "For Marie, Gilles and Lucie.", "Per Marie, Gilles e Lucie.", "Para Marie, Gilles y Lucie.", "Per a Marie, Gilles i Lucie.", "Do Marie, Gilles agus Lucie."],
    CreditsBody => ["Un jeu de Guiwald. Code libre (licence MIT). Police Lilita One (SIL OFL).", "A game by Guiwald. Open source (MIT licence). Lilita One font (SIL OFL).", "Un gioco di Guiwald. Codice libero (licenza MIT). Font Lilita One (SIL OFL).", "Un juego de Guiwald. Código libre (licencia MIT). Fuente Lilita One (SIL OFL).", "Un joc de Guiwald. Codi lliure (llicència MIT). Tipografia Lilita One (SIL OFL).", "Cluiche le Guiwald. Foinse oscailte (ceadúnas MIT). Cló Lilita One (SIL OFL)."],
    Soon => ["Bientôt", "Soon", "Presto", "Pronto", "Prompte", "Go luath"],

    // --- Univers --------------------------------------------------------------------------------
    UniGeo => ["Atelier", "Workshop", "Bottega", "Taller", "Taller", "Ceardlann"],
    UniPre => ["Le Pré", "The Meadow", "Il Prato", "El Prado", "El Prat", "An Móinéar"],
    UniFlotte => ["Flotte", "Fleet", "Flotta", "Flota", "Flota", "Cabhlach"],

    // --- Difficultés -----------------------------------------------------------------------------
    Easy => ["Facile", "Easy", "Facile", "Fácil", "Fàcil", "Éasca"],
    Medium => ["Moyen", "Medium", "Medio", "Medio", "Mitjà", "Meánach"],
    Hard => ["Difficile", "Hard", "Difficile", "Difícil", "Difícil", "Deacair"],
    Expert => ["Expert", "Expert", "Esperto", "Experto", "Expert", "Saineolaí"],
    Lucifer => ["Lucifer", "Lucifer", "Lucifer", "Lucifer", "Lucifer", "Lucifer"],
    EasyDesc => ["Pour découvrir : petites grilles, raisonnements simples.", "To get started: small grids, simple reasoning.", "Per iniziare: griglie piccole, ragionamenti semplici.", "Para empezar: tableros pequeños, razonamientos sencillos.", "Per a començar: graelles xicotetes, raonaments senzills.", "Le tosú: greillí beaga, réasúnaíocht shimplí."],
    MediumDesc => ["Des grilles plus grandes et quelques déductions fines.", "Bigger grids and a few subtle deductions.", "Griglie più grandi e qualche deduzione sottile.", "Tableros más grandes y algunas deducciones sutiles.", "Graelles més grans i algunes deduccions subtils.", "Greillí níos mó agus roinnt réasúnaíochta caolchúisí."],
    HardDesc => ["Grandes grilles, raisonnements sur plusieurs régions à la fois.", "Large grids, reasoning across several regions at once.", "Griglie grandi, ragionamenti su più regioni alla volta.", "Tableros grandes, razonamientos sobre varias regiones a la vez.", "Graelles grans, raonaments sobre diverses regions alhora.", "Greillí móra, réasúnaíocht ar roinnt réigiún le chéile."],
    ExpertDesc => ["Pour les mordus.", "For true enthusiasts.", "Per i più accaniti.", "Para los más enganchados.", "Per als més enganxats.", "Dóibh siúd atá gafa."],
    LuciferDesc => ["Trois erreurs et c'est perdu. Aucune aide.", "Three mistakes and you lose. No help.", "Tre errori e hai perso. Nessun aiuto.", "Tres errores y pierdes. Sin ayudas.", "Tres errors i perds. Sense ajuda.", "Trí bhotún agus cailleann tú. Gan aon chabhair."],
    ExpertLocked => ["Finis les {} premières grilles Difficiles, ou réussis l'Épreuve d'entrée.", "Finish the first {} Hard grids, or pass the entrance trial.", "Finisci le prime {} griglie Difficili, o supera la prova d'ingresso.", "Termina los primeros {} tableros Difíciles, o supera la prueba de acceso.", "Acaba les primeres {} graelles Difícils, o supera la prova d'accés.", "Críochnaigh na chéad {} greille den leibhéal Deacair, nó faigh pas sa triail iontrála."],
    LuciferLocked => ["Finis les {} premières grilles Expert, ou franchis la Porte.", "Finish the first {} Expert grids, or go through the Gate.", "Finisci le prime {} griglie Esperto, o varca la Porta.", "Termina los primeros {} tableros Experto, o cruza la Puerta.", "Acaba les primeres {} graelles Expert, o travessa la Porta.", "Críochnaigh na chéad {} greille den leibhéal Saineolaí, nó téigh tríd an nGeata."],
    LevelN => ["Niveau {}", "Level {}", "Livello {}", "Nivel {}", "Nivell {}", "Leibhéal {}"],
    LevelsDone => ["{} / {} grilles", "{} / {} grids", "{} / {} griglie", "{} / {} tableros", "{} / {} graelles", "Greillí: {} / {}"],
    Locked => ["Verrouillé", "Locked", "Bloccato", "Bloqueado", "Bloquejat", "Faoi ghlas"],
    VariantTwo => ["Deux par ligne", "Two per line", "Due per linea", "Dos por línea", "Dos per línia", "Dhá cheann i ngach líne"],
    VariantKnight => ["Piquants longs", "Long spines", "Aculei lunghi", "Púas largas", "Pues llargues", "Spíonta fada"],
    VariantTwoRule => ["Deux pièces par ligne, par colonne et par région, et jamais collées.", "Two pieces per row, per column and per region, never touching.", "Due pezzi per riga, per colonna e per regione, mai a contatto.", "Dos piezas por fila, por columna y por región, sin tocarse nunca.", "Dos peces per fila, per columna i per regió, sense tocar-se mai.", "Dhá phíosa i ngach ró, i ngach colún agus i ngach réigiún, gan teagmháil choíche."],
    VariantKnightRule => ["Une pièce par ligne, colonne et région. Jamais collées, ni à un saut de cavalier.", "One piece per row, column and region. Never touching, and never a knight's move apart.", "Un pezzo per riga, colonna e regione. Mai a contatto, né a un salto di cavallo.", "Una pieza por fila, columna y región. Sin tocarse, ni a un salto de caballo.", "Una peça per fila, columna i regió. Sense tocar-se, ni a un salt de cavall.", "Píosa amháin i ngach ró, colún agus réigiún. Gan teagmháil choíche, ná léim ridire eatarthu."],
    Trial => ["Épreuve d'entrée", "Entrance trial", "Prova d'ingresso", "Prueba de acceso", "Prova d'accés", "Triail iontrála"],
    TrialDesc => ["Une grille Difficile, à finir sans erreur. Réussie, elle ouvre Expert tout de suite.", "One Hard grid, to finish without a mistake. Pass it and Expert opens at once.", "Una griglia Difficile, da finire senza errori. Superata, apre subito Esperto.", "Un tablero Difícil que hay que terminar sin ningún error. Si lo superas, Experto se abre enseguida.", "Una graella Difícil que cal acabar sense cap error. Si la superes, Expert s'obri de seguida.", "Greille Dheacair amháin, le críochnú gan bhotún. Má éiríonn leat, osclaítear Saineolaí láithreach."],
    TrialGo => ["Tenter l'Épreuve", "Take the trial", "Tenta la prova", "Intentar la prueba", "Intentar la prova", "Tabhair faoin triail"],
    TrialLost => ["Une erreur : l'Épreuve est manquée. Le prochain essai prendra une autre grille.", "One mistake: you failed the trial. The next attempt will use another grid.", "Un errore: prova non superata. Il prossimo tentativo userà un'altra griglia.", "Un error: no has superado la prueba. El próximo intento usará otro tablero.", "Un error: no has superat la prova. El pròxim intent farà servir una altra graella.", "Botún amháin: theip ort sa triail. Úsáidfear greille eile sa chéad iarracht eile."],
    TrialWon => ["Expert est ouvert !", "Expert is open!", "Esperto è aperto!", "¡Experto está abierto!", "Expert està obert!", "Tá Saineolaí oscailte!"],

    // --- Partie ----------------------------------------------------------------------------------
    Errors => ["Erreurs : {}", "Mistakes: {}", "Errori: {}", "Errores: {}", "Errors: {}", "Botúin: {}"],
    Undo => ["Annuler", "Undo", "Annulla", "Deshacer", "Desfer", "Cealaigh"],
    Redo => ["Refaire", "Redo", "Ripeti", "Rehacer", "Refer", "Athdhéan"],
    HintMore => ["Touche encore Indice pour en savoir plus.", "Tap Hint again to learn more.", "Tocca di nuovo Indizio per saperne di più.", "Toca otra vez Pista para saber más.", "Toca una altra vegada Pista per a saber-ne més.", "Brúigh Leid arís chun tuilleadh a fháil."],
    TechNeighbors => ["Voisines", "Neighbours", "Vicine", "Vecinas", "Veïnes", "Comharsana"],
    TechComplete => ["Complète", "Complete", "Completa", "Completa", "Completa", "Lán"],
    TechLastCells => ["Dernière place", "Last spot", "Ultimo posto", "Último hueco", "Últim lloc", "An áit dheireanach"],
    TechConfined => ["Confinement", "Confined", "Confinamento", "Confinamiento", "Confinament", "Teorannú"],
    TechSqueeze => ["Étouffement", "Squeeze", "Soffocamento", "Asfixia", "Asfíxia", "Brú"],
    TechPair => ["Paire", "Pair", "Coppia", "Pareja", "Parella", "Péire"],
    TechTriple => ["Triplet", "Triple", "Tripletta", "Trío", "Trio", "Triúr"],
    TechQuad => ["Quadruplet", "Quad", "Quartetto", "Cuarteto", "Quartet", "Ceathrar"],
    TechContradiction => ["Impasse", "Dead end", "Vicolo cieco", "Callejón sin salida", "Atzucac", "Bealach caoch"],
    TechBadCross => ["Croix de trop", "Wrong cross", "Croce sbagliata", "Cruz de más", "Creu de més", "Cros mícheart"],
    Hint => ["Indice", "Hint", "Indizio", "Pista", "Pista", "Leid"],
    HintCost => ["compte une erreur", "counts as a mistake", "conta come un errore", "cuenta como un error", "compta com un error", "áirítear mar bhotún é"],
    HintFree => ["gratuit", "free", "gratis", "gratis", "de franc", "saor in aisce"],
    Restart => ["Recommencer", "Restart", "Ricomincia", "Reiniciar", "Reiniciar", "Tosaigh arís"],
    Paused => ["Pause", "Paused", "Pausa", "Pausa", "Pausa", "Ar sos"],
    Resume => ["Reprendre", "Resume", "Riprendi", "Reanudar", "Reprendre", "Lean ort"],
    Quit => ["Quitter la grille", "Leave the grid", "Esci dalla griglia", "Salir del tablero", "Eixir de la graella", "Fág an ghreille"],

    // --- Victoire et défaite ---------------------------------------------------------------------
    Bravo => ["Bravo !", "Well done!", "Bravo!", "¡Bien hecho!", "Molt bé!", "Maith thú!"],
    Solved => ["Grille finie", "Grid solved", "Griglia risolta", "Tablero resuelto", "Graella resolta", "Greille réitithe"],
    NoMistake => ["Sans erreur", "No mistakes", "Senza errori", "Sin errores", "Sense errors", "Gan bhotún"],
    UnderTime => ["En moins de {}", "Under {}", "In meno di {}", "En menos de {}", "En menys de {}", "Faoi bhun {}"],
    MedalBronze => ["Bronze", "Bronze", "Bronzo", "Bronce", "Bronze", "Cré-umha"],
    MedalSilver => ["Argent", "Silver", "Argento", "Plata", "Plata", "Airgead"],
    MedalGold => ["Or", "Gold", "Oro", "Oro", "Or", "Ór"],
    NewRecord => ["Record !", "New best!", "Nuovo record!", "¡Nuevo récord!", "Nou rècord!", "Curiarracht nua!"],
    BestTime => ["Record : {}", "Best: {}", "Record: {}", "Récord: {}", "Rècord: {}", "Curiarracht: {}"],
    Next => ["Suivant", "Next", "Avanti", "Siguiente", "Següent", "Ar aghaidh"],
    Replay => ["Rejouer", "Replay", "Rigioca", "Repetir", "Repetir", "Imir arís"],
    Menu => ["Menu", "Menu", "Menu", "Menú", "Menú", "Roghchlár"],
    Lost => ["Perdu…", "Lost…", "Hai perso…", "Has perdido…", "Has perdut…", "Caillte…"],
    LostReason => ["Trois erreurs : la grille est perdue.", "Three mistakes: the grid is lost.", "Tre errori: la griglia è persa.", "Tres errores: el tablero está perdido.", "Tres errors: la graella està perduda.", "Trí bhotún: tá an ghreille caillte."],
    Retry => ["Réessayer", "Try again", "Riprova", "Reintentar", "Tornar a provar", "Triail arís"],
    CampaignDone => ["Campagne terminée !", "Campaign complete!", "Campagna completata!", "¡Campaña completada!", "Campanya completada!", "Feachtas críochnaithe!"],

    // --- Indices ---------------------------------------------------------------------------------
    HintNeighbors => ["Deux pièces ne se touchent jamais, même en diagonale : les cases autour de cette pièce sont exclues.", "Two pieces never touch, not even diagonally: the cells around this piece are ruled out.", "Due pezzi non si toccano mai, nemmeno in diagonale: le caselle intorno a questo pezzo sono escluse.", "Dos piezas nunca se tocan, ni siquiera en diagonal: las casillas alrededor de esta pieza quedan descartadas.", "Dos peces no es toquen mai, ni tan sols en diagonal: les caselles del voltant d'esta peça queden descartades.", "Ní bhíonn dhá phíosa i dteagmháil choíche, fiú go trasnánach: tá na cearnóga timpeall an phíosa seo as an áireamh."],
    HintCompleteRow => ["Cette ligne a déjà sa pièce : ses autres cases sont exclues.", "This row already has its piece: its other cells are ruled out.", "Questa riga ha già il suo pezzo: le sue altre caselle sono escluse.", "Esta fila ya tiene su pieza: sus demás casillas quedan descartadas.", "Esta fila ja té la seua peça: les altres caselles queden descartades.", "Tá a phíosa ag an ró seo cheana féin: tá a chearnóga eile as an áireamh."],
    HintCompleteCol => ["Cette colonne a déjà sa pièce : ses autres cases sont exclues.", "This column already has its piece: its other cells are ruled out.", "Questa colonna ha già il suo pezzo: le sue altre caselle sono escluse.", "Esta columna ya tiene su pieza: sus demás casillas quedan descartadas.", "Esta columna ja té la seua peça: les altres caselles queden descartades.", "Tá a phíosa ag an gcolún seo cheana féin: tá a chearnóga eile as an áireamh."],
    HintCompleteRegion => ["Cette région a déjà sa pièce : ses autres cases sont exclues.", "This region already has its piece: its other cells are ruled out.", "Questa regione ha già il suo pezzo: le sue altre caselle sono escluse.", "Esta región ya tiene su pieza: sus demás casillas quedan descartadas.", "Esta regió ja té la seua peça: les altres caselles queden descartades.", "Tá a phíosa ag an réigiún seo cheana féin: tá a chearnóga eile as an áireamh."],
    HintLastRow => ["Il ne reste qu'une case libre dans cette ligne : la pièce y va.", "Only one free cell is left in this row: the piece goes there.", "In questa riga resta una sola casella libera: il pezzo va lì.", "En esta fila solo queda una casilla libre: la pieza va ahí.", "En esta fila només queda una casella lliure: la peça va allí.", "Níl fágtha sa ró seo ach cearnóg shaor amháin: is ansin a théann an píosa."],
    HintLastCol => ["Il ne reste qu'une case libre dans cette colonne : la pièce y va.", "Only one free cell is left in this column: the piece goes there.", "In questa colonna resta una sola casella libera: il pezzo va lì.", "En esta columna solo queda una casilla libre: la pieza va ahí.", "En esta columna només queda una casella lliure: la peça va allí.", "Níl fágtha sa cholún seo ach cearnóg shaor amháin: is ansin a théann an píosa."],
    HintLastRegion => ["Il ne reste qu'une case libre dans cette région : la pièce y va.", "Only one free cell is left in this region: the piece goes there.", "In questa regione resta una sola casella libera: il pezzo va lì.", "En esta región solo queda una casilla libre: la pieza va ahí.", "En esta regió només queda una casella lliure: la peça va allí.", "Níl fágtha sa réigiún seo ach cearnóg shaor amháin: is ansin a théann an píosa."],
    HintRegionInRow => ["Les cases libres de cette région sont toutes dans la même ligne : la pièce de cette ligne est dans la région. Le reste de la ligne est exclu.", "All the free cells of this region are in one row: that row's piece is in the region. The rest of the row is ruled out.", "Le caselle libere di questa regione sono tutte nella stessa riga: il pezzo di quella riga è nella regione. Il resto della riga è escluso.", "Las casillas libres de esta región están todas en la misma fila: la pieza de esa fila está en la región. El resto de la fila queda descartado.", "Les caselles lliures d'esta regió estan totes en la mateixa fila: la peça d'eixa fila està en la regió. La resta de la fila queda descartada.", "Tá cearnóga saora an réigiúin seo ar fad sa ró céanna: is sa réigiún seo atá píosa an ró sin. Tá an chuid eile den ró as an áireamh."],
    HintRegionInCol => ["Les cases libres de cette région sont toutes dans la même colonne : la pièce de cette colonne est dans la région. Le reste de la colonne est exclu.", "All the free cells of this region are in one column: that column's piece is in the region. The rest of the column is ruled out.", "Le caselle libere di questa regione sono tutte nella stessa colonna: il pezzo di quella colonna è nella regione. Il resto della colonna è escluso.", "Las casillas libres de esta región están todas en la misma columna: la pieza de esa columna está en la región. El resto de la columna queda descartado.", "Les caselles lliures d'esta regió estan totes en la mateixa columna: la peça d'eixa columna està en la regió. La resta de la columna queda descartada.", "Tá cearnóga saora an réigiúin seo ar fad sa cholún céanna: is sa réigiún seo atá píosa an cholúin sin. Tá an chuid eile den cholún as an áireamh."],
    HintRowInRegion => ["Les cases libres de cette ligne sont toutes dans la même région : la pièce de cette région est sur la ligne. Le reste de la région est exclu.", "All the free cells of this row are in one region: that region's piece is on this row. The rest of the region is ruled out.", "Le caselle libere di questa riga sono tutte nella stessa regione: il pezzo di quella regione è su questa riga. Il resto della regione è escluso.", "Las casillas libres de esta fila están todas en la misma región: la pieza de esa región está en esta fila. El resto de la región queda descartado.", "Les caselles lliures d'esta fila estan totes en la mateixa regió: la peça d'eixa regió està en esta fila. La resta de la regió queda descartada.", "Tá cearnóga saora an ró seo ar fad sa réigiún céanna: is sa ró seo atá píosa an réigiúin sin. Tá an chuid eile den réigiún as an áireamh."],
    HintColInRegion => ["Les cases libres de cette colonne sont toutes dans la même région : la pièce de cette région est dans la colonne. Le reste de la région est exclu.", "All the free cells of this column are in one region: that region's piece is in this column. The rest of the region is ruled out.", "Le caselle libere di questa colonna sono tutte nella stessa regione: il pezzo di quella regione è in questa colonna. Il resto della regione è escluso.", "Las casillas libres de esta columna están todas en la misma región: la pieza de esa región está en esta columna. El resto de la región queda descartado.", "Les caselles lliures d'esta columna estan totes en la mateixa regió: la peça d'eixa regió està en esta columna. La resta de la regió queda descartada.", "Tá cearnóga saora an cholúin seo ar fad sa réigiún céanna: is sa cholún seo atá píosa an réigiúin sin. Tá an chuid eile den réigiún as an áireamh."],
    HintRegionsInRows => ["Ces {} régions tiennent dans {} lignes : leurs pièces occupent toutes ces lignes. Le reste de ces lignes est exclu.", "These {} regions fit inside {} rows: their pieces fill those rows. The rest of those rows is ruled out.", "Queste {} regioni stanno in {} righe: i loro pezzi occupano quelle righe. Il resto di quelle righe è escluso.", "Estas {} regiones caben en {} filas: sus piezas ocupan esas filas. El resto de esas filas queda descartado.", "Estes {} regions caben en {} files: les seues peces ocupen eixes files. La resta d'eixes files queda descartada.", "Tá {} réigiún anseo laistigh de {} ró: líonann a bpíosaí na rónna sin. Tá an chuid eile de na rónna sin as an áireamh."],
    HintRegionsInCols => ["Ces {} régions tiennent dans {} colonnes : leurs pièces occupent toutes ces colonnes. Le reste de ces colonnes est exclu.", "These {} regions fit inside {} columns: their pieces fill those columns. The rest of those columns is ruled out.", "Queste {} regioni stanno in {} colonne: i loro pezzi occupano quelle colonne. Il resto di quelle colonne è escluso.", "Estas {} regiones caben en {} columnas: sus piezas ocupan esas columnas. El resto de esas columnas queda descartado.", "Estes {} regions caben en {} columnes: les seues peces ocupen eixes columnes. La resta d'eixes columnes queda descartada.", "Tá {} réigiún anseo laistigh de {} cholún: líonann a bpíosaí na colúin sin. Tá an chuid eile de na colúin sin as an áireamh."],
    HintRowsInRegions => ["Ces {} lignes tiennent dans {} régions : leurs pièces sont celles de ces régions. Le reste de ces régions est exclu.", "These {} rows fit inside {} regions: their pieces are those regions' pieces. The rest of those regions is ruled out.", "Queste {} righe stanno in {} regioni: i loro pezzi sono i pezzi di quelle regioni. Il resto di quelle regioni è escluso.", "Estas {} filas caben en {} regiones: sus piezas son las de esas regiones. El resto de esas regiones queda descartado.", "Estes {} files caben en {} regions: les seues peces són les d'eixes regions. La resta d'eixes regions queda descartada.", "Tá {} ró anseo laistigh de {} réigiún: is iad píosaí na réigiún sin a bpíosaí. Tá an chuid eile de na réigiúin sin as an áireamh."],
    HintColsInRegions => ["Ces {} colonnes tiennent dans {} régions : leurs pièces sont celles de ces régions. Le reste de ces régions est exclu.", "These {} columns fit inside {} regions: their pieces are those regions' pieces. The rest of those regions is ruled out.", "Queste {} colonne stanno in {} regioni: i loro pezzi sono i pezzi di quelle regioni. Il resto di quelle regioni è escluso.", "Estas {} columnas caben en {} regiones: sus piezas son las de esas regiones. El resto de esas regiones queda descartado.", "Estes {} columnes caben en {} regions: les seues peces són les d'eixes regions. La resta d'eixes regions queda descartada.", "Tá {} cholún anseo laistigh de {} réigiún: is iad píosaí na réigiún sin a bpíosaí. Tá an chuid eile de na réigiúin sin as an áireamh."],
    HintRowsInCols => ["Ces {} lignes n'ont de cases libres que dans {} colonnes : ces colonnes sont prises. Le reste de ces colonnes est exclu.", "These {} rows only have free cells in {} columns: those columns are taken. The rest of those columns is ruled out.", "Queste {} righe hanno caselle libere solo in {} colonne: quelle colonne sono occupate. Il resto di quelle colonne è escluso.", "Estas {} filas solo tienen casillas libres en {} columnas: esas columnas están ocupadas. El resto de esas columnas queda descartado.", "Estes {} files només tenen caselles lliures en {} columnes: eixes columnes estan ocupades. La resta d'eixes columnes queda descartada.", "Tá {} ró anseo nach bhfuil a gcearnóga saora ach laistigh de {} cholún: tá na colúin sin tógtha. Tá an chuid eile de na colúin sin as an áireamh."],
    HintColsInRows => ["Ces {} colonnes n'ont de cases libres que dans {} lignes : ces lignes sont prises. Le reste de ces lignes est exclu.", "These {} columns only have free cells in {} rows: those rows are taken. The rest of those rows is ruled out.", "Queste {} colonne hanno caselle libere solo in {} righe: quelle righe sono occupate. Il resto di quelle righe è escluso.", "Estas {} columnas solo tienen casillas libres en {} filas: esas filas están ocupadas. El resto de esas filas queda descartado.", "Estes {} columnes només tenen caselles lliures en {} files: eixes files estan ocupades. La resta d'eixes files queda descartada.", "Tá {} cholún anseo nach bhfuil a gcearnóga saora ach laistigh de {} ró: tá na rónna sin tógtha. Tá an chuid eile de na rónna sin as an áireamh."],
    HintSqueeze => ["Une pièce sur la case qui clignote exclurait toutes les cases libres de la zone surlignée : elle ne peut pas y aller.", "A piece on the blinking cell would rule out every free cell of the highlighted area: it can't go there.", "Un pezzo sulla casella che lampeggia escluderebbe tutte le caselle libere della zona evidenziata: non può andare lì.", "Una pieza en la casilla que parpadea descartaría todas las casillas libres de la zona resaltada: no puede ir ahí.", "Una peça en la casella que parpelleja descartaria totes les caselles lliures de la zona destacada: no pot anar allí.", "Chuirfeadh píosa ar an gcearnóg atá ag caochadh gach cearnóg shaor sa limistéar aibhsithe as an áireamh: ní féidir leis dul ansin."],
    HintContraCross => ["Essaie une pièce sur la case qui clignote : elle mène à une impasse. Cette case est donc exclue.", "Try a piece on the blinking cell: it leads to a dead end. So that cell is ruled out.", "Prova a mettere un pezzo sulla casella che lampeggia: porta a un vicolo cieco. Quindi quella casella è esclusa.", "Prueba a poner una pieza en la casilla que parpadea: lleva a un callejón sin salida. Así que esa casilla queda descartada.", "Prova de posar una peça en la casella que parpelleja: porta a un atzucac. Per tant, eixa casella queda descartada.", "Triail píosa ar an gcearnóg atá ag caochadh: sroicheann tú bealach caoch. Mar sin, tá an chearnóg sin as an áireamh."],
    HintContraStar => ["Essaie une croix sur la case qui clignote : elle mène à une impasse. La pièce y va donc.", "Try a cross on the blinking cell: it leads to a dead end. So the piece goes there.", "Prova a mettere una croce sulla casella che lampeggia: porta a un vicolo cieco. Quindi il pezzo va lì.", "Prueba a poner una cruz en la casilla que parpadea: lleva a un callejón sin salida. Así que la pieza va ahí.", "Prova de posar una creu en la casella que parpelleja: porta a un atzucac. Per tant, la peça va allí.", "Triail cros ar an gcearnóg atá ag caochadh: sroicheann tú bealach caoch. Mar sin, is ansin a théann an píosa."],
    HintBadCross => ["Une croix est sur une case de la solution. Touche-la pour l'effacer.", "A cross is on a cell of the solution. Tap it to erase it.", "C'è una croce su una casella della soluzione. Toccala per cancellarla.", "Hay una cruz en una casilla de la solución. Tócala para borrarla.", "Hi ha una creu en una casella de la solució. Toca-la per a esborrar-la.", "Tá cros ar chearnóg den réiteach. Tapáil í chun í a scriosadh."],
    HintNone => ["Pas d'indice ici.", "No hint here.", "Nessun indizio qui.", "Aquí no hay pista.", "Ací no hi ha cap pista.", "Níl leid ar bith anseo."],
    HintNeighborsKnight => ["Piquants longs : deux pièces ne sont jamais à un saut de cavalier l'une de l'autre. Les cases surlignées autour de cette pièce sont exclues.", "Long spines: two pieces are never a knight's move apart. The highlighted cells around this piece are ruled out.", "Aculei lunghi: due pezzi non sono mai a un salto di cavallo l'uno dall'altro. Le caselle evidenziate intorno a questo pezzo sono escluse.", "Púas largas: dos piezas nunca están a un salto de caballo una de otra. Las casillas resaltadas alrededor de esta pieza quedan descartadas.", "Pues llargues: dos peces mai no estan a un salt de cavall l'una de l'altra. Les caselles destacades al voltant d'esta peça queden descartades.", "Spíonta fada: ní bhíonn dhá phíosa léim ridire óna chéile choíche. Tá na cearnóga aibhsithe timpeall an phíosa seo as an áireamh."],
    HintCompleteRowK => ["Cette ligne a déjà ses {} pièces : ses autres cases sont exclues.", "This row already has its {} pieces: its other cells are ruled out.", "Questa riga ha già i suoi {} pezzi: le sue altre caselle sono escluse.", "Esta fila ya tiene sus {} piezas: sus demás casillas quedan descartadas.", "Esta fila ja té les seues {} peces: les altres caselles queden descartades.", "Tá a {} phíosa ag an ró seo cheana féin: tá a chearnóga eile as an áireamh."],
    HintCompleteColK => ["Cette colonne a déjà ses {} pièces : ses autres cases sont exclues.", "This column already has its {} pieces: its other cells are ruled out.", "Questa colonna ha già i suoi {} pezzi: le sue altre caselle sono escluse.", "Esta columna ya tiene sus {} piezas: sus demás casillas quedan descartadas.", "Esta columna ja té les seues {} peces: les altres caselles queden descartades.", "Tá a {} phíosa ag an gcolún seo cheana féin: tá a chearnóga eile as an áireamh."],
    HintCompleteRegionK => ["Cette région a déjà ses {} pièces : ses autres cases sont exclues.", "This region already has its {} pieces: its other cells are ruled out.", "Questa regione ha già i suoi {} pezzi: le sue altre caselle sono escluse.", "Esta región ya tiene sus {} piezas: sus demás casillas quedan descartadas.", "Esta regió ja té les seues {} peces: les altres caselles queden descartades.", "Tá a {} phíosa ag an réigiún seo cheana féin: tá a chearnóga eile as an áireamh."],
    HintLastRowK => ["Il ne reste que {} cases libres dans cette ligne, autant que de pièces qui lui manquent : chacune reçoit une pièce.", "Only {} free cells are left in this row, as many as its missing pieces: each one gets a piece.", "In questa riga restano solo {} caselle libere, tante quanti i pezzi che le mancano: ognuna riceve un pezzo.", "En esta fila solo quedan {} casillas libres, tantas como las piezas que le faltan: cada una recibe una pieza.", "En esta fila només queden {} caselles lliures, tantes com les peces que li falten: cadascuna rep una peça.", "Níl fágtha sa ró seo ach {} chearnóg shaora, an líon céanna agus atá de phíosaí in easnamh air: faigheann gach ceann acu píosa."],
    HintLastColK => ["Il ne reste que {} cases libres dans cette colonne, autant que de pièces qui lui manquent : chacune reçoit une pièce.", "Only {} free cells are left in this column, as many as its missing pieces: each one gets a piece.", "In questa colonna restano solo {} caselle libere, tante quanti i pezzi che le mancano: ognuna riceve un pezzo.", "En esta columna solo quedan {} casillas libres, tantas como las piezas que le faltan: cada una recibe una pieza.", "En esta columna només queden {} caselles lliures, tantes com les peces que li falten: cadascuna rep una peça.", "Níl fágtha sa cholún seo ach {} chearnóg shaora, an líon céanna agus atá de phíosaí in easnamh air: faigheann gach ceann acu píosa."],
    HintLastRegionK => ["Il ne reste que {} cases libres dans cette région, autant que de pièces qui lui manquent : chacune reçoit une pièce.", "Only {} free cells are left in this region, as many as its missing pieces: each one gets a piece.", "In questa regione restano solo {} caselle libere, tante quanti i pezzi che le mancano: ognuna riceve un pezzo.", "En esta región solo quedan {} casillas libres, tantas como las piezas que le faltan: cada una recibe una pieza.", "En esta regió només queden {} caselles lliures, tantes com les peces que li falten: cadascuna rep una peça.", "Níl fágtha sa réigiún seo ach {} chearnóg shaora, an líon céanna agus atá de phíosaí in easnamh air: faigheann gach ceann acu píosa."],
    HintRegionInRowK => ["Les cases libres de cette région sont toutes dans la même ligne, et il manque {} pièces à l'une comme à l'autre : ce sont les mêmes. Le reste de la ligne est exclu.", "All the free cells of this region are in one row, and both are missing {} pieces: they are the same pieces. The rest of the row is ruled out.", "Le caselle libere di questa regione sono tutte nella stessa riga, e a entrambe mancano {} pezzi: sono gli stessi. Il resto della riga è escluso.", "Las casillas libres de esta región están todas en la misma fila, y a ambas les faltan {} piezas: son las mismas. El resto de la fila queda descartado.", "Les caselles lliures d'esta regió estan totes en la mateixa fila, i a totes dos els falten {} peces: són les mateixes. La resta de la fila queda descartada.", "Tá cearnóga saora an réigiúin seo ar fad sa ró céanna, agus tá {} phíosa in easnamh ar an dá cheann: is iad na píosaí céanna iad. Tá an chuid eile den ró as an áireamh."],
    HintRegionInColK => ["Les cases libres de cette région sont toutes dans la même colonne, et il manque {} pièces à l'une comme à l'autre : ce sont les mêmes. Le reste de la colonne est exclu.", "All the free cells of this region are in one column, and both are missing {} pieces: they are the same pieces. The rest of the column is ruled out.", "Le caselle libere di questa regione sono tutte nella stessa colonna, e a entrambe mancano {} pezzi: sono gli stessi. Il resto della colonna è escluso.", "Las casillas libres de esta región están todas en la misma columna, y a ambas les faltan {} piezas: son las mismas. El resto de la columna queda descartado.", "Les caselles lliures d'esta regió estan totes en la mateixa columna, i a totes dos els falten {} peces: són les mateixes. La resta de la columna queda descartada.", "Tá cearnóga saora an réigiúin seo ar fad sa cholún céanna, agus tá {} phíosa in easnamh ar an dá cheann: is iad na píosaí céanna iad. Tá an chuid eile den cholún as an áireamh."],
    HintRowInRegionK => ["Les cases libres de cette ligne sont toutes dans la même région, et il manque {} pièces à l'une comme à l'autre : ce sont les mêmes. Le reste de la région est exclu.", "All the free cells of this row are in one region, and both are missing {} pieces: they are the same pieces. The rest of the region is ruled out.", "Le caselle libere di questa riga sono tutte nella stessa regione, e a entrambe mancano {} pezzi: sono gli stessi. Il resto della regione è escluso.", "Las casillas libres de esta fila están todas en la misma región, y a ambas les faltan {} piezas: son las mismas. El resto de la región queda descartado.", "Les caselles lliures d'esta fila estan totes en la mateixa regió, i a totes dos els falten {} peces: són les mateixes. La resta de la regió queda descartada.", "Tá cearnóga saora an ró seo ar fad sa réigiún céanna, agus tá {} phíosa in easnamh ar an dá cheann: is iad na píosaí céanna iad. Tá an chuid eile den réigiún as an áireamh."],
    HintColInRegionK => ["Les cases libres de cette colonne sont toutes dans la même région, et il manque {} pièces à l'une comme à l'autre : ce sont les mêmes. Le reste de la région est exclu.", "All the free cells of this column are in one region, and both are missing {} pieces: they are the same pieces. The rest of the region is ruled out.", "Le caselle libere di questa colonna sono tutte nella stessa regione, e a entrambe mancano {} pezzi: sono gli stessi. Il resto della regione è escluso.", "Las casillas libres de esta columna están todas en la misma región, y a ambas les faltan {} piezas: son las mismas. El resto de la región queda descartado.", "Les caselles lliures d'esta columna estan totes en la mateixa regió, i a totes dos els falten {} peces: són les mateixes. La resta de la regió queda descartada.", "Tá cearnóga saora an cholúin seo ar fad sa réigiún céanna, agus tá {} phíosa in easnamh ar an dá cheann: is iad na píosaí céanna iad. Tá an chuid eile den réigiún as an áireamh."],
    HintSqueezeK => ["Une pièce sur la case qui clignote ne laisserait plus assez de place aux pièces de la zone surlignée : elle ne peut pas y aller.", "A piece on the blinking cell would leave too little room for the pieces of the highlighted area: it can't go there.", "Un pezzo sulla casella che lampeggia non lascerebbe abbastanza spazio ai pezzi della zona evidenziata: non può andare lì.", "Una pieza en la casilla que parpadea no dejaría sitio suficiente para las piezas de la zona resaltada: no puede ir ahí.", "Una peça en la casella que parpelleja no deixaria prou espai per a les peces de la zona destacada: no pot anar allí.", "Ní fhágfadh píosa ar an gcearnóg atá ag caochadh dóthain spáis do phíosaí an limistéir aibhsithe: ní féidir leis dul ansin."],

    // --- Défi du jour, Lucifer, la Porte, Chrono ---------------------------------------------
    Share => ["Partager", "Share", "Condividi", "Compartir", "Compartir", "Roinn"],
    Copied => ["Message copié", "Message copied", "Messaggio copiato", "Mensaje copiado", "Missatge copiat", "Teachtaireacht chóipeáilte"],
    ShareFailed => ["Partage impossible", "Couldn't share", "Impossibile condividere", "No se ha podido compartir", "No s'ha pogut compartir", "Níorbh fhéidir é a roinnt"],
    HintsN => ["Indices : {}", "Hints: {}", "Indizi: {}", "Pistas: {}", "Pistes: {}", "Leideanna: {}"],
    CaughtUp => ["Défi rattrapé", "Played later", "Sfida recuperata", "Reto recuperado", "Repte recuperat", "Dúshlán déanta níos déanaí"],
    DailyPlay => ["Jouer le défi", "Play the challenge", "Gioca la sfida", "Jugar el reto", "Jugar el repte", "Imir an dúshlán"],
    DailyCatchUp => ["Rattraper ce défi", "Catch up on this one", "Recupera questa sfida", "Recuperar este reto", "Recuperar este repte", "Imir an dúshlán seo anois"],
    DailyLateNote => ["Un défi rattrapé rapporte ses étoiles, mais ne compte pas pour la série.", "A challenge played later earns its stars, but doesn't count towards the streak.", "Una sfida recuperata dà le sue stelle, ma non conta per la serie.", "Un reto recuperado da sus estrellas, pero no cuenta para la racha.", "Un repte recuperat dona les seues estreles, però no compta per a la ratxa.", "Faigheann dúshlán a imrítear níos déanaí a réaltaí, ach ní áirítear é sa tsraith."],
    CurtainHint => ["Touche le rideau pour commencer.", "Tap the curtain to start.", "Tocca il sipario per iniziare.", "Toca el telón para empezar.", "Toca el teló per a començar.", "Tapáil an cuirtín chun tosú."],
    Book => ["Livre des aurores", "Book of Dawns", "Libro delle aurore", "Libro de las auroras", "Llibre de les aurores", "Leabhar na Camhaoire"],
    GoldenDawn => ["Aube dorée", "Golden dawn", "Alba dorata", "Alba dorada", "Alba daurada", "Camhaoir órga"],
    Attempts => ["Tentatives : {}", "Attempts: {}", "Tentativi: {}", "Intentos: {}", "Intents: {}", "Iarrachtaí: {}"],
    Gate => ["La Porte", "The Gate", "La Porta", "La Puerta", "La Porta", "An Geata"],
    GateDesc => ["Une grille Expert 11×11, à finir sans erreur, sans indice et sans croix automatiques. Franchie, elle ouvre Lucifer.", "An 11×11 Expert grid, to finish with no mistakes, no hints and no automatic crosses. Get through it and Lucifer opens.", "Una griglia Esperto 11×11, da finire senza errori, senza indizi e senza croci automatiche. Superata, apre Lucifer.", "Un tablero Experto de 11×11 que hay que terminar sin errores, sin pistas y sin cruces automáticas. Si lo superas, se abre Lucifer.", "Una graella Expert d'11×11 que cal acabar sense errors, sense pistes i sense creus automàtiques. Si la superes, s'obri Lucifer.", "Greille Saineolaí 11×11, le críochnú gan bhotún, gan leid agus gan crosa uathoibríocha. Má éiríonn leat, osclaítear Lucifer."],
    GateGo => ["Franchir la Porte", "Go through the Gate", "Varca la Porta", "Cruzar la Puerta", "Travessar la Porta", "Téigh tríd an nGeata"],
    GateLost => ["Une erreur : la Porte reste fermée. Le prochain essai prendra une autre grille.", "One mistake: the Gate stays shut. The next attempt will use another grid.", "Un errore: la Porta resta chiusa. Il prossimo tentativo userà un'altra griglia.", "Un error: la Puerta sigue cerrada. El próximo intento usará otro tablero.", "Un error: la Porta continua tancada. El pròxim intent farà servir una altra graella.", "Botún amháin: fanann an Geata dúnta. Úsáidfear greille eile sa chéad iarracht eile."],
    GateWon => ["Lucifer est ouvert !", "Lucifer is open!", "Lucifer è aperto!", "¡Lucifer está abierto!", "Lucifer està obert!", "Tá Lucifer oscailte!"],
    Draft => ["Brouillon", "Draft", "Bozza", "Borrador", "Esborrany", "Dréacht"],
    Dawn => ["L'aube", "Dawn", "L'alba", "El alba", "L'alba", "An Chamhaoir"],
    TierDone => ["Palier {} acquis !", "Step {} cleared!", "Gradino {} superato!", "¡Peldaño {} superado!", "Graó {} superat!", "Céim {} bainte amach!"],
    TimeLeft => ["restant", "left", "rimanente", "restante", "restant", "fágtha"],
    TimeUp => ["Temps écoulé", "Time's up", "Tempo scaduto", "Se acabó el tiempo", "S'ha acabat el temps", "Tá an t-am istigh"],
    UniJardin => ["Jardin", "Garden", "Giardino", "Jardín", "Jardí", "Gairdín"],
    Ghost => ["Fantôme", "Ghost", "Fantasma", "Fantasma", "Fantasma", "Taibhse"],
    GhostDesc => ["Montre le rythme de ton record pendant une manche.", "Shows the pace of your best run during a round.", "Mostra il ritmo del tuo record durante una manche.", "Muestra el ritmo de tu récord durante una ronda.", "Mostra el ritme del teu rècord durant una ronda.", "Taispeántar luas do churiarrachta le linn babhta."],

    // --- Collection ---------------------------------------------------------------------------
    Vitrine => ["Vitrine", "Showcase", "Vetrina", "Vitrina", "Vitrina", "Taispeántas"],
    Sentier => ["Sentier", "Trail", "Sentiero", "Sendero", "Sendera", "Cosán"],
    TryIt => ["Essayer", "Try it", "Provalo", "Probar", "Provar", "Triail é"],
    TabEffects => ["Effets", "Effects", "Effetti", "Efectos", "Efectes", "Éifeachtaí"],
    TabBadges => ["Insignes", "Badges", "Distintivi", "Insignias", "Insígnies", "Suaitheantais"],
    TabNotebook => ["Carnet", "Notebook", "Taccuino", "Cuaderno", "Quadern", "Leabhrán"],
    TabNecklaces => ["Colliers", "Necklaces", "Collane", "Collares", "Collars", "Muincí"],
    TabAlmanac => ["Almanach", "Almanac", "Almanacco", "Almanaque", "Almanac", "Almanag"],

    // --- Réglages de la v1 ------------------------------------------------------------------------
    FreeReserve => ["Réserve libre", "Free play", "Gioco libero", "Juego libre", "Joc lliure", "Imirt shaor"],
    SpeedMode => ["Mode vitesse", "Speed mode", "Modalità veloce", "Modo rápido", "Mode ràpid", "Mód tapa"],
    SpeedModeDesc => ["Les animations passent en un éclair.", "Animations go by in a flash.", "Le animazioni passano in un lampo.", "Las animaciones pasan en un instante.", "Les animacions passen en un instant.", "Imíonn na beochana i bhfaiteadh na súl."],
    ReducedMotion => ["Animations réduites", "Reduced motion", "Animazioni ridotte", "Animaciones reducidas", "Animacions reduïdes", "Gluaiseacht laghdaithe"],
    ReducedMotionDesc => ["Moins de mouvement à l'écran.", "Less movement on screen.", "Meno movimento sullo schermo.", "Menos movimiento en pantalla.", "Menys moviment en la pantalla.", "Níos lú gluaiseachta ar an scáileán."],
    QuickReplay => ["Rejeu accéléré", "Quick replay", "Replay veloce", "Repetición rápida", "Repetició ràpida", "Athsheinm thapa"],
    QuickReplayDesc => ["À la fin, ta partie se rejoue en 3 secondes.", "At the end, your game replays in 3 seconds.", "Alla fine, la tua partita si rivede in 3 secondi.", "Al final, vuelves a ver tu partida en 3 segundos.", "Al final, tornes a veure la teua partida en 3 segons.", "Ag an deireadh, athsheinntear do chluiche i 3 shoicind."],
    Vibrations => ["Vibrations", "Vibration", "Vibrazione", "Vibración", "Vibració", "Crith"],
    LeftHanded => ["Gaucher", "Left-handed", "Mancino", "Zurdo", "Esquerrà", "Ciotóg"],
    LeftHandedDesc => ["Les outils sous la grille changent de côté.", "The tools under the grid swap sides.", "Gli strumenti sotto la griglia cambiano lato.", "Las herramientas bajo el tablero cambian de lado.", "Les eines davall de la graella canvien de costat.", "Aistrítear na huirlisí faoin ngreille go dtí an taobh eile."],
    PairDots => ["Repères « Deux par ligne »", "“Two per line” markers", "Segni «Due per linea»", "Marcas «Dos por línea»", "Marques «Dos per línia»", "Marcóirí “Dhá cheann i ngach líne”"],
    PairDotsDesc => ["Deux points par ligne, qui s'éteignent quand tu poses.", "Two dots per line, fading as you place pieces.", "Due punti per linea, che si spengono quando posi i pezzi.", "Dos puntos por línea, que se apagan al colocar piezas.", "Dos punts per línia, que s'apaguen en posar peces.", "Dhá phonc i ngach líne, a mhúchtar de réir a chéile."],
    Backup => ["Code de secours", "Backup code", "Codice di riserva", "Código de recuperación", "Codi de recuperació", "Cód cúltaca"],
    BackupDesc => ["Toute ta progression en un texte, à garder ou à recoller sur un autre téléphone.", "All your progress in one code, to keep or paste on another phone.", "Tutti i tuoi progressi in un testo, da conservare o incollare su un altro telefono.", "Todo tu progreso en un texto, para guardarlo o pegarlo en otro teléfono.", "Tot el teu progrés en un text, per a guardar-lo o apegar-lo en un altre telèfon.", "Do dhul chun cinn ar fad in aon téacs amháin, le coinneáil nó le greamú ar fhón eile."],
    BackupSave => ["Envoyer mon code", "Send my code", "Invia il mio codice", "Enviar mi código", "Enviar el meu codi", "Seol mo chód"],
    BackupLoad => ["Coller un code", "Paste a code", "Incolla un codice", "Pegar un código", "Apegar un codi", "Greamaigh cód"],
    BackupPrompt => ["Colle ici ton code de secours :", "Paste your backup code here:", "Incolla qui il tuo codice di riserva:", "Pega aquí tu código de recuperación:", "Apega ací el teu codi de recuperació:", "Greamaigh do chód cúltaca anseo:"],
    BackupBad => ["Ce code n'est pas valable.", "This code isn't valid.", "Questo codice non è valido.", "Este código no es válido.", "Este codi no és vàlid.", "Níl an cód seo bailí."],
    BackupNone => ["Copie d'abord ton code, puis touche ici.", "Copy your code first, then tap here.", "Copia prima il tuo codice, poi tocca qui.", "Copia primero tu código y luego toca aquí.", "Copia primer el teu codi i després toca ací.", "Cóipeáil do chód ar dtús, ansin tapáil anseo."],
    BackupConfirm => ["Remplacer ta progression par celle du code ?", "Replace your progress with the code's?", "Sostituire i tuoi progressi con quelli del codice?", "¿Sustituir tu progreso por el del código?", "Substituir el teu progrés pel del codi?", "An cód a chur in ionad do dhul chun cinn?"],
    BackupDone => ["Progression restaurée !", "Progress restored!", "Progressi ripristinati!", "¡Progreso restaurado!", "Progrés restaurat!", "Dul chun cinn athchóirithe!"],
    Replace => ["Remplacer", "Replace", "Sostituisci", "Sustituir", "Substituir", "Ionadaigh"],
    Cancel => ["Annuler", "Cancel", "Annulla", "Cancelar", "Cancel·lar", "Cealaigh"],
    // Les cartes du code de secours (`src/secours.rs`).
    DejaUnePartie => ["J'ai déjà une partie", "I already have a game", "Ho già una partita", "Ya tengo una partida", "Ja tinc una partida", "Tá cluiche agam cheana"],
    // Le nom des réglages, puis celui du bouton « Envoyer mon code ».
    DejaAide => ["Dans le Notoca où se trouve ta partie : {}, tout en bas, « {} », puis « Copier ».", "In the Notoca that has your game: {}, at the very bottom, “{}”, then “Copy”.", "Nel Notoca dove si trova la tua partita: {}, in fondo, «{}», poi «Copia».", "En el Notoca donde está tu partida: {}, abajo del todo, «{}», y luego «Copiar».", "En el Notoca on està la teua partida: {}, a baix de tot, «{}», i després «Copiar».", "Sa Notoca ina bhfuil do chluiche: {}, ag an mbun ar fad, “{}”, ansin “Cóipeáil”."],
    RetourTuto => ["Revenir au tutoriel", "Back to the tutorial", "Torna al tutorial", "Volver al tutorial", "Torna al tutorial", "Ar ais chuig an treoir"],
    GrillesFinies => ["Grilles finies", "Grids finished", "Griglie finite", "Tableros terminados", "Graelles acabades", "Greillí críochnaithe"],
    Ici => ["Ici", "Here", "Qui", "Aquí", "Ací", "Anseo"],
    DansLeCode => ["Dans le code", "In the code", "Nel codice", "En el código", "En el codi", "Sa chód"],
    PartieDAvant => ["Partie d'avant", "Previous game", "Partita di prima", "Partida anterior", "Partida d'abans", "Cluiche roimhe seo"],
    ReprendreAvant => ["Reprendre la partie d'avant", "Go back to the previous game", "Riprendi la partita di prima", "Volver a la partida anterior", "Torna a la partida d'abans", "Fill ar an gcluiche roimhe seo"],
    ReprendreAvantQ => ["Reprendre la partie d'avant ?", "Go back to the previous game?", "Riprendere la partita di prima?", "¿Volver a la partida anterior?", "Tornar a la partida d'abans?", "Filleadh ar an gcluiche roimhe seo?"],
    PlusIci => ["Attention : tu as plus de grilles ici.", "Careful: you have more grids here.", "Attenzione: qui hai più griglie.", "Cuidado: aquí tienes más tableros.", "Compte: ací tens més graelles.", "Aire: tá níos mó greillí agat anseo."],
    GardeeIci => ["Ta partie d'ici est gardée : tu pourras la reprendre dans les Réglages.", "Your game here is kept: you can go back to it in Settings.", "La partita di qui viene conservata: potrai riprenderla nelle Impostazioni.", "Tu partida de aquí se guarda: podrás recuperarla en Ajustes.", "La teua partida d'ací es guarda: la podràs recuperar en Ajustos.", "Coinnítear do chluiche anseo: is féidir filleadh air sna Socruithe."],
    PartieInchangee => ["Ta partie n'a pas changé.", "Your game hasn't changed.", "La tua partita non è cambiata.", "Tu partida no ha cambiado.", "La teua partida no ha canviat.", "Níor athraigh do chluiche."],
    CopieEntier => ["Copie le code en entier, puis réessaie.", "Copy the whole code, then try again.", "Copia tutto il codice, poi riprova.", "Copia el código entero y vuelve a probar.", "Copia el codi sencer i torna-ho a provar.", "Cóipeáil an cód ar fad, ansin bain triail eile as."],
    RienAColler => ["Il n'y a rien à coller.", "There's nothing to paste.", "Non c'è niente da incollare.", "No hay nada que pegar.", "No hi ha res per a apegar.", "Níl aon rud le greamú."],
    PartieVide => ["Cette partie est vide.", "This game is empty.", "Questa partita è vuota.", "Esta partida está vacía.", "Esta partida està buida.", "Tá an cluiche seo folamh."],
    CodeVide => ["Ce code est celui d'une partie vide.", "This code is from an empty game.", "Questo codice è di una partita vuota.", "Este código es de una partida vacía.", "Este codi és d'una partida buida.", "Is ó chluiche folamh an cód seo."],
    CodeOuEst => ["Prends le code dans le Notoca où se trouve ta partie.", "Get the code from the Notoca that has your game.", "Prendi il codice nel Notoca dove si trova la tua partita.", "Saca el código del Notoca donde está tu partida.", "Agafa el codi en el Notoca on està la teua partida.", "Faigh an cód sa Notoca ina bhfuil do chluiche."],

    // --- Les vies (docs/idees/vies.md) -----------------------------------------------------------
    Lives => ["Vies", "Lives", "Vite", "Vidas", "Vides", "Saolta"],
    LivesDesc => ["Une erreur coûte un cœur. Tu en as trois.", "A mistake costs a heart. You have three.", "Un errore costa un cuore. Ne hai tre.", "Un error cuesta un corazón. Tienes tres.", "Un error costa un cor. En tens tres.", "Cosnaíonn botún croí. Tá trí cinn agat."],
    LivesLost => ["Plus de cœurs : la grille est perdue.", "No hearts left: the grid is lost.", "Niente più cuori: la griglia è persa.", "No quedan corazones: el tablero está perdido.", "No queden cors: la graella està perduda.", "Níl croí ar bith fágtha: tá an ghreille caillte."],
    HintBulb => ["prend une ampoule", "uses a bulb", "usa una lampadina", "gasta una bombilla", "gasta una bombeta", "úsáideann sé bolgán"],
    HintHeart => ["coûte un cœur", "costs a heart", "costa un cuore", "cuesta un corazón", "costa un cor", "cosnaíonn sé croí"],

    // --- Les boîtes et les tableaux ---------------------------------------------------------------
    Tableau => ["Le tableau", "The picture", "Il quadro", "El cuadro", "El quadre", "An pictiúr"],
    TableauCompte => ["{} · niveaux {} à {} · boîtes : {} / 30", "{} · levels {} to {} · boxes: {} / 30", "{} · livelli {}-{} · scatole: {} / 30", "{} · niveles {} a {} · cajas: {} / 30", "{} · nivells {} a {} · caixes: {} / 30", "{} · leibhéil {}-{} · boscaí: {} / 30"],
    NiveauxDeA => ["Niveaux {} à {}", "Levels {} to {}", "Livelli {}-{}", "Niveles {} a {}", "Nivells {} a {}", "Leibhéil {}-{}"],
    RideauAu => ["Se dévoile au niveau {}", "Unveiled at level {}", "Si svela al livello {}", "Se descubre en el nivel {}", "Es descobrix al nivell {}", "Nochtfar é ag leibhéal {}"],
    RideauLever => ["Lever le rideau", "Raise the curtain", "Alza il sipario", "Levantar el telón", "Alçar el teló", "Ardaigh an cuirtín"],
    TableauVenir => ["Tableau à venir", "Picture coming soon", "Quadro in arrivo", "Cuadro en camino", "Quadre en camí", "Pictiúr ag teacht"],
    TableauVenirSous => ["Tes boîtes y sont déjà comptées.", "Your boxes already count.", "Le tue scatole contano già.", "Tus cajas ya cuentan.", "Les teues caixes ja compten.", "Tá do bhoscaí san áireamh cheana."],
    TableauMenthe => ["L'objet arrive", "The object appears", "L'oggetto arriva", "El objeto llega", "L'objecte arriba", "Tagann an rud"],
    TableauLilas => ["Il prend des couleurs", "It gets its colours", "Prende colore", "Se llena de color", "S'ompli de color", "Líontar le dathanna é"],
    TableauDoree => ["Il s'anime et brille", "It comes alive and shines", "Si anima e brilla", "Cobra vida y brilla", "Cobra vida i brilla", "Beoann sé agus lonraíonn sé"],
    ObjPommier => ["Le pommier", "The apple tree", "Il melo", "El manzano", "La pomera", "An crann úll"],
    ObjMaison => ["La maisonnette", "The cottage", "La casetta", "La casita", "La caseta", "An teachín"],
    ObjBouquet => ["Le bouquet", "The posy", "Il mazzolino", "El ramillete", "El ramell", "An pósae"],
    ObjChampignon => ["Le champignon", "The mushroom", "Il fungo", "La seta", "El bolet", "An beacán"],
    ObjSoleil => ["Le soleil", "The sun", "Il sole", "El sol", "El sol", "An ghrian"],
    ObjMare => ["La mare", "The duck pond", "Lo stagno", "El estanque", "La bassa", "An lochán"],
    ObjCerfVolant => ["Le cerf-volant", "The kite", "L'aquilone", "La cometa", "La milotxa", "An eitleog"],
    ObjMoulin => ["Le moulin", "The windmill", "Il mulino", "El molino", "El molí", "An muileann gaoithe"],
    ObjRuche => ["La ruche", "The beehive", "L'alveare", "La colmena", "El rusc", "An choirceog"],
    ObjHerisson => ["Le hérisson", "The hedgehog", "Il riccio", "El erizo", "L'eriçó", "An ghráinneog"],
    ObjAttend => ["Un objet t'attend ici", "Something is waiting here", "Qui ti aspetta qualcosa", "Algo te espera aquí", "Alguna cosa t'espera ací", "Tá rud éigin ag fanacht anseo"],
    ObjArrive => ["{} arrive", "{} appears", "{} arriva", "{} llega", "{} arriba", "{} tagtha!"],
    ObjColore => ["{} prend des couleurs", "{} gets its colours", "{} prende colore", "{} se llena de color", "{} s'ompli de color", "{} lán de dhathanna"],
    ObjBrille => ["{} s'anime et brille", "{} comes alive and shines", "{} si anima e brilla", "{} cobra vida y brilla", "{} cobra vida i brilla", "{} beo agus ag lonrú"],
    ObjEtoile => ["Une étoile", "A star", "Una stella", "Una estrella", "Una estrela", "Réalta"],
    ObjArrivent => ["{} arrivent", "{} appear", "{} arrivano", "{} llegan", "{} arriben", "{} tagtha!"],
    ObjColorent => ["{} prennent des couleurs", "{} get their colours", "{} prendono colore", "{} se llenan de color", "{} s'omplin de color", "{} lán de dhathanna"],
    ObjBrillent => ["{} s'animent et brillent", "{} come alive and shine", "{} si animano e brillano", "{} cobran vida y brillan", "{} cobren vida i brillen", "{} beo agus ag lonrú"],
    VersionsSous => ["Trois versions, trois boîtes", "Three versions, three boxes", "Tre versioni, tre scatole", "Tres versiones, tres cajas", "Tres versions, tres caixes", "Trí leagan, trí bhosca"],
    VersionNormale => ["Normale", "Normal", "Normale", "Normal", "Normal", "Normálta"],
    VersionCorsee => ["Corsée", "Tricky", "Impegnativa", "Complicada", "Complicada", "Casta"],
    VersionArdue => ["Ardue", "Tough", "Ardua", "Ardua", "Àrdua", "Dian"],
    CondFinir => ["Finis la grille.", "Finish the grid.", "Finisci la griglia.", "Termina el tablero.", "Acaba la graella.", "Críochnaigh an ghreille."],
    // La carte coupe cette phrase à sa dernière virgule : les deux conditions, puis le temps.
    CondArdue => ["Sans erreur ni indice, en {} au plus.", "No mistakes, no hints, within {}.", "Senza errori né indizi, entro {}.", "Sin errores ni pistas, en {} como mucho.", "Sense errors ni pistes, en {} com a molt.", "Gan bhotún ná leid, laistigh de {}."],
    BoiteGagnee => ["Gagnée", "Won", "Vinta", "Ganada", "Guanyada", "Buaite"],
    VersionsAussi => ["En finissant une version, tu gagnes aussi les boîtes des plus faciles.", "Finishing a version also wins you the boxes of the easier ones.", "Finendo una versione vinci anche le scatole di quelle più facili.", "Al terminar una versión ganas también las cajas de las más fáciles.", "En acabar una versió guanyes també les caixes de les més fàcils.", "Buann tú boscaí na leaganacha níos éasca freisin."],
    BoitesAuto => ["Croix automatiques allumées : aucune boîte à gagner.", "Automatic crosses are on: no box to win.", "Croci automatiche attive: nessuna scatola da vincere.", "Cruces automáticas activadas: no se ganan cajas.", "Creus automàtiques activades: no es guanyen caixes.", "Crosa uathoibríocha ar siúl: gan bosca le buachan."],
    BoitesAutoFin => ["Croix automatiques : pas de boîte cette fois.", "Automatic crosses: no box this time.", "Croci automatiche: niente scatola stavolta.", "Cruces automáticas: esta vez, sin caja.", "Creus automàtiques: esta vegada, sense caixa.", "Crosa uathoibríocha: gan bhosca an uair seo."],
    SuiteLilas => ["Boîte lilas : version corsée", "Lilac box: tricky version", "Scatola lilla: versione impegnativa", "Caja lila: versión complicada", "Caixa lila: versió complicada", "Bosca liathchorcra: leagan casta"],
    SuiteDoree => ["Boîte dorée : version ardue", "Golden box: tough version", "Scatola dorata: versione ardua", "Caja dorada: versión ardua", "Caixa daurada: versió àrdua", "Bosca órga: leagan dian"],
    TropTard => ["Trop tard pour la dorée : {} au plus.", "Too late for the golden box: {} at most.", "Troppo tardi per la dorata: {} al massimo.", "Demasiado tarde para la dorada: {} como mucho.", "Massa tard per a la daurada: {} com a molt.", "Rómhall don bhosca órga: {} ar a mhéad."],
    DoreePropre => ["La dorée se gagne sans erreur ni indice.", "Golden box: no mistakes, no hints.", "La dorata si vince senza errori né indizi.", "La dorada se gana sin errores ni pistas.", "La daurada es guanya sense errors ni pistes.", "An bosca órga: gan bhotún ná leid."],
    DoreeTout => ["Dorée : sans erreur ni indice, en {}.", "Golden box: no mistakes or hints, in {}.", "Dorata: senza errori né indizi, entro {}.", "Dorada: sin errores ni pistas, en {}.", "Daurada: sense errors ni pistes, en {}.", "Bosca órga: gan bhotún ná leid, laistigh de {}."],
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholders_match_english() {
        for &t in T::ALL {
            let r = row(t);
            let n = r[1].matches("{}").count();
            for (i, s) in r.iter().enumerate() {
                if !s.is_empty() {
                    assert_eq!(s.matches("{}").count(), n, "{t:?} langue {i}");
                }
            }
        }
    }

    #[test]
    fn codes() {
        assert_eq!(Lang::from_code("fr-FR"), Some(Lang::Fr));
        assert_eq!(Lang::from_code("ca-ES-valencia"), Some(Lang::Va));
        assert_eq!(Lang::from_code("ga-IE"), Some(Lang::Ga));
        assert_eq!(Lang::from_code("de"), None);
    }
}
