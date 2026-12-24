use crate::crafting as cr;
use crate::folk::Folk;
use crate::landmarks::SiteKind;
use crate::quests::{place_band, Event, Reward};
use crate::zones;

pub const XP_KILLS: u64 = 18;
pub const GOLD_KILLS: u64 = 20;
pub const FINALE_MULT: u64 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Errand {
    Bring(&'static str, u32),
    Slay(&'static str, u32),
    Elite(u32),
    Carry(Folk),
    Clear(SiteKind, u32),
    Dive(u32),
    Boss,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tale {
    pub place: &'static str,
    pub giver: Folk,
    pub title: &'static str,
    pub ask: &'static str,
    pub thanks: &'static str,
    pub errand: Errand,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bag {
    pub count: u32,
    pub item: u64,
    pub deepest: u32,
}

use Errand::*;

pub const TALES: [Tale; 32] = [
    Tale {
        place: "Campos",
        giver: Folk::Mayor,
        title: "Gente nova na vila",
        ask: "Manchas roxas nasceram na terra e os javalis endoidaram. Comece por eles, por favor. E, veja bem: se à noite uma voz chamar seu nome, não responda.",
        thanks: "Bom trabalho! Que voz? Ora, conversa de gente antiga. Esqueça que toquei no assunto.",
        errand: Slay("Boar", 5),
    },
    Tale {
        place: "Campos",
        giver: Folk::Farmer,
        title: "Fome não espera",
        ask: "O trigo perto da mancha nasce torto, todo virado para o poço velho. Nunca vi planta fazer isso. Traga trigo de terra limpa para eu salvar a semente.",
        thanks: "Este está são! Sabe o poço velho? Ontem ele me chamou com a voz da minha mãe. Faz dez anos que ela se foi.",
        errand: Bring("Wheat", 6),
    },
    Tale {
        place: "Campos",
        giver: Folk::Smith,
        title: "Recado para a bruxa",
        ask: "Desentupi o poço velho. No fundo tinha uma placa de bronze. Oito furos e umas letras gastas. Não é obra minha. Leve à bruxa.",
        thanks: "Oito furos, oito pedras: é um lacre. E rasparam o nome de quem o fez. A primeira pedra é o Âmbar, que o Rei Gosma engoliu.",
        errand: Carry(Folk::Witch),
    },
    Tale {
        place: "Campos",
        giver: Folk::Mayor,
        title: "A coroa do Rei Gosma",
        ask: "Um lacre? Veja bem, nunca ouvi falar. Mas se o Rei Gosma comeu o que não devia, alguém precisa resolver. O covil dele fica nos Campos.",
        thanks: "O Âmbar dos Campos! Vou guardá-lo no cofre. É igualzinho ao do desenho... Que desenho? Nenhum, nenhum.",
        errand: Boss,
    },
    Tale {
        place: "Floresta",
        giver: Folk::Cook,
        title: "Sopa de sombra",
        ask: "Os cogumelos da Floresta deram para andar, e um deles recitou a minha receita inteirinha! Traga dos que ficam parados. Sopa boa não conversa.",
        thanks: "Quietinhos, que maravilha! Mas me diga uma coisa: quem foi ensinar a minha receita ao mato?",
        errand: Bring(cr::MUSHROOM, 12),
    },
    Tale {
        place: "Floresta",
        giver: Folk::Witch,
        title: "Ossos na noite",
        ask: "Os esqueletos da Floresta andam em círculos. Não caçam ninguém. Alguém os chamou e eles não acham o caminho. Dê descanso a dez deles.",
        thanks: "Reparou como caíram? Todos com a mão apontada para baixo. O chamado vem de lá.",
        errand: Slay("Wolf", 10),
    },
    Tale {
        place: "Floresta",
        giver: Folk::Smith,
        title: "Boca de caverna",
        ask: "Toda caverna daqui faz o mesmo som. Três batidas, pausa, três batidas. Goteira não conta até três. Limpe uma, abra o baú e escute.",
        thanks: "Então você também ouviu. Eu bati de volta, uma vez só. A pedra respondeu com a minha batida.",
        errand: Clear(SiteKind::Cave, 1),
    },
    Tale {
        place: "Floresta",
        giver: Folk::Witch,
        title: "O Ancião que esqueceu",
        ask: "O Ancião dos Cogumelos me ensinou a ouvir a mata. Ouviu fundo demais e hoje só repete o que vem de baixo. Ele guarda a Esmeralda. Dê descanso a ele.",
        thanks: "No fim ele falou com a própria voz? “Alguém respondeu.” Foi o que disse... Preciso descobrir quem.",
        errand: Boss,
    },
    Tale {
        place: "Deserto",
        giver: Folk::Merchant,
        title: "Rota fechada",
        ask: "Duas caravanas perdidas! E sabe quem contou a rota aos saqueadores? A minha própria voz, saindo de um buraco na areia! Abra caminho para mim, sim?",
        thanks: "Passagem livre! De hoje em diante só negocio por escrito. Pela minha voz eu não respondo mais.",
        errand: Slay("Pirate", 14),
    },
    Tale {
        place: "Deserto",
        giver: Folk::Merchant,
        title: "Mapa por um preço",
        ask: "Um saqueador vende o mapa das ruínas, mas só aceita peças de metal. Dez! É um roubo, eu sei. Choramos juntos depois.",
        thanks: "Negócio fechado! Que estranho... o mapa mostra oito terras iguais às nossas. Só que debaixo do chão.",
        errand: Bring(cr::METAL_PART, 10),
    },
    Tale {
        place: "Deserto",
        giver: Folk::Mayor,
        title: "A sala acesa",
        ask: "As ruínas do Deserto são mais velhas que as vilas. Eu as deixaria em paz, mas a bruxa insiste. Limpe duas, abra os baús e, por favor, conte só a mim.",
        thanks: "Um mural de gente cavando um poço, numa seca antiga. E, lá no fundo, alguém ouvindo... Não espalhe, sim?",
        errand: Clear(SiteKind::Ruin, 2),
    },
    Tale {
        place: "Deserto",
        giver: Folk::Smith,
        title: "Pavio curto",
        ask: "O Bombardeiro das Dunas quer explodir o chão até chegar na voz. Acha que ela é amiga. Usa o Vidro do Deserto de espoleta. Corra.",
        thanks: "Vidro inteiro. Bom. No pavio dele tinha uma palavra riscada, a mesma que a pedra repete: “Fiquem”.",
        errand: Boss,
    },
    Tale {
        place: "Taiga",
        giver: Folk::Fisher,
        title: "Peixe para o inverno",
        ask: "Meu irmão pescava comigo na Taiga. Num inverno, o gelo chamou por ele, e ele foi. Traga duas trutas-tigre. De barriga cheia eu conto o resto.",
        thanks: "Eu também ouvi o chamado. Era a voz do nosso pai. Eu fiquei sentado, ele se levantou. Foi só essa a diferença.",
        errand: Bring("Tiger Trout", 2),
    },
    Tale {
        place: "Taiga",
        giver: Folk::Fisher,
        title: "Os olhos do bando",
        ask: "Hoje chamam meu irmão de Caçador da Taiga. Os abutres gritam quando alguém chega perto dele. Derrube alguns, sem pressa e sem raiva.",
        thanks: "Escute... é só o vento. Eu tinha esquecido como ele era bonito.",
        errand: Slay("Crow", 16),
    },
    Tale {
        place: "Taiga",
        giver: Folk::Witch,
        title: "Marcas na neve",
        ask: "Quem escuta a voz por muito tempo ganha força e perde o rosto. São esses os inimigos de elite. Vença seis na Taiga e repare nos olhos deles.",
        thanks: "Todos olhavam para baixo. Então a corrupção não é veneno. É um chamado, forte demais para quem ouve.",
        errand: Elite(6),
    },
    Tale {
        place: "Taiga",
        giver: Folk::Fisher,
        title: "O fim da caçada",
        ask: "Chegou a hora. Se meu irmão ainda souber quem é, diga que o barco está no mesmo lugar. Se não souber, faça ele descansar. O covil fica na Taiga.",
        thanks: "Ele perguntou do barco? Então era ele, no fim. Obrigado. O Quartzo vai para o cofre. A vara dele fica comigo.",
        errand: Boss,
    },
    Tale {
        place: "Tundra",
        giver: Folk::Farmer,
        title: "Raiz de gelo",
        ask: "A beterraba da Tundra está crescendo com a raiz para cima, fugindo do chão! Traga dez. Planta não mente, e quero saber o que assusta tanto a coitada.",
        thanks: "Encostei o ouvido nela. Sabe o que ouvi? Gente chamando para o jantar. Isso não é ameaça, é saudade.",
        errand: Bring("Beetroot", 10),
    },
    Tale {
        place: "Tundra",
        giver: Folk::Smith,
        title: "Couro de verdade",
        ask: "Você vai descer às Profundezas. Lá o frio morde. Traga couro, eu faço o forro. E se baterem três vezes, não bata de volta.",
        thanks: "Feio e quente. Serve. Ah, limpei mais um pouco a placa do poço. Já dá para ler uma palavra: “Perdão”.",
        errand: Bring(cr::LEATHER, 30),
    },
    Tale {
        place: "Tundra",
        giver: Folk::Witch,
        title: "Descida ao escuro",
        ask: "Escolha qualquer caverna limpa: todas descem para o mesmo lugar. Vença o quinto andar das Profundezas e repare bem em quem mora lá.",
        thanks: "Terras como as nossas, sem céu, e senhores que você já conhece? São lembranças. Algo lá embaixo copia tudo o que ouve.",
        errand: Dive(5),
    },
    Tale {
        place: "Tundra",
        giver: Folk::Farmer,
        title: "O broto que não dorme",
        ask: "O Broto Glacial criou raiz em cima do Gelo Antigo e puxa a voz para cima, feito água. Praga assim a gente arranca inteira, senão volta.",
        thanks: "Cinco pedras! Sabe que, quando o broto caiu, a voz disse meu nome bem baixinho? Quase respondi, de pena.",
        errand: Boss,
    },
    Tale {
        place: "Montanhas",
        giver: Folk::Smith,
        title: "Ouro que canta",
        ask: "O ouro das Montanhas guarda som. Traga quinze minérios. Faço um sino, e a gente ouve o que ficou preso nele.",
        thanks: "Tocou. Eram mineiros, e riam: “Achamos companhia!”. Cavavam um poço, e lá do fundo alguém ria junto.",
        errand: Bring(cr::GOLD_ORE, 15),
    },
    Tale {
        place: "Montanhas",
        giver: Folk::Mayor,
        title: "Os que curam a pedra",
        ask: "Os xamãs goblins cantam para o Colosso e a pedra dele se fecha. E a canção... Veja bem, apenas faça com que parem. Por favor.",
        thanks: "Silêncio, enfim. Minha avó me fazia dormir com aquela canção. Sim, exatamente aquela. Eu devia ter contado.",
        errand: Slay("Goblin Shaman", 14),
    },
    Tale {
        place: "Montanhas",
        giver: Folk::Merchant,
        title: "Passagem alta",
        ask: "Com covil na serra, caravana não passa. Limpe dois! E ouça esta, que hoje é de graça: há um nome de família nos recibos das oito pedras. Vou confirmar.",
        thanks: "Primeira carroça em dez anos! E confirmei: quem pagou pelas oito pedras do lacre foi a família do prefeito.",
        errand: Clear(SiteKind::Lair, 2),
    },
    Tale {
        place: "Montanhas",
        giver: Folk::Smith,
        title: "Rachar a montanha",
        ask: "O Colosso das Montanhas cresceu em volta da Ametista. Rocha com voz. Bata onde brilha. Depois teremos uma conversa com o prefeito.",
        thanks: "Partiu bem no meio. O prefeito viu a Ametista e chorou. Prometeu contar tudo quando faltar só uma pedra.",
        errand: Boss,
    },
    Tale {
        place: "Selva",
        giver: Folk::Cook,
        title: "Banquete na Selva",
        ask: "O perfume da Matriarca Rubra tem cheiro da comida da sua infância! Muita gente entrou na Selva sorrindo e não voltou. Traga ervas raras: farei um antídoto!",
        thanks: "Cheire! Horrível, não é? Perfeito! Com isto no nariz, saudade nenhuma leva você embora.",
        errand: Bring("RareHerb", 6),
    },
    Tale {
        place: "Selva",
        giver: Folk::Farmer,
        title: "Donos do rio",
        ask: "Os orcs brutos fecharam o rio da Selva e as crianças estão com sede. São lentos, mas uma investida derruba uma casa. Saia da frente!",
        thanks: "A água voltou! Os orcs só estavam com medo: rio acima ela corre roxa. Medo a gente entende, não é?",
        errand: Slay("Hippo", 14),
    },
    Tale {
        place: "Selva",
        giver: Folk::Witch,
        title: "Mais fundo",
        ask: "Falta saber o que ela quer. Vença o décimo andar das Profundezas. Depois não lute e não responda. Apenas escute até o fim.",
        thanks: "“Fiquem.” É tudo o que ela pede. Os mineiros conversaram com ela por anos. Um dia lacraram o poço e foram embora.",
        errand: Dive(10),
    },
    Tale {
        place: "Selva",
        giver: Folk::Cook,
        title: "A última flor",
        ask: "Antídoto pronto, faca afiada, panela no fogo! A Matriarca guarda o Rubi entre as pétalas. Corte pela raiz e volte para jantar. Volte mesmo, ouviu?",
        thanks: "O Rubi! Agora sente e coma. Pus um prato a mais na mesa hoje. Não sei para quem. Só me pareceu certo.",
        errand: Boss,
    },
    Tale {
        place: "Gelo Eterno",
        giver: Folk::Mayor,
        title: "Fim do mapa",
        ask: "Falta uma pedra, e eu prometi. Minha família cavou o poço e o lacrou. E quem respondeu à voz fui eu. A elite do Gelo Eterno cerca a Safira. Abra caminho.",
        thanks: "Ela me chamou com a voz da filha que perdi. Eu disse: “Estou aqui”. Bastou para tudo acordar. Ajude-me a consertar.",
        errand: Elite(12),
    },
    Tale {
        place: "Gelo Eterno",
        giver: Folk::Fisher,
        title: "Isca de luz",
        ask: "O peixe glacial vive onde nem a voz chega. Traga um. Quero saber como alguém aguenta tanto silêncio.",
        thanks: "Veja, ele procura os outros, encosta e sossega. Então é isso. Não é o silêncio que dói. É ficar só.",
        errand: Bring("Glacier Fish", 1),
    },
    Tale {
        place: "Gelo Eterno",
        giver: Folk::Smith,
        title: "O último vigia",
        ask: "O Arqueiro do Gelo Eterno vigia o lacre desde o primeiro dia e guarda a Safira. Ninguém foi avisar que o turno acabou. Vá você.",
        thanks: "Oito pedras, oito furos. Encaixei todas, e a placa se leu inteira: “Perdão. Um dia voltamos.” Nunca voltaram.",
        errand: Boss,
    },
    Tale {
        place: "Gelo Eterno",
        giver: Folk::Witch,
        title: "Até logo",
        ask: "As pedras abrem o caminho até o fundo. Vença o andar 60 das Profundezas. Ela vai mandar todas as lembranças que tem. Depois, diga o que ninguém disse a ela: “Até logo”.",
        thanks: "Você se despediu, e ela parou de chamar. A terra ainda vai demorar a sarar. Mas, pela primeira vez, ela dorme.",
        errand: Dive(60),
    },
];

pub const PLOT: u8 = 1;
pub const STORY: &str = "A corrupção acordou";
pub const ENDING: &str = "A voz dorme. O que já subiu ainda precisa de quem limpe a terra.";
pub const BRIDGE: &str = "O que parecia uma estrela partida eram as oito pedras de um lacre. As que você já trouxe estão no cofre, e o que elas prendiam acordou.";

const LEARNED: [&str; 8] = [
    "Uma voz chama do fundo do poço. Oito pedras formavam o lacre que a prendia.",
    "O chamado vem de baixo, e alguém aqui de cima respondeu.",
    "Sob o chão há cópias das nossas terras, e a voz repete: “Fiquem”.",
    "A corrupção não é veneno. É um chamado forte demais para quem ouve.",
    "Algo nas Profundezas copia tudo o que ouve. Na placa do lacre se lê “Perdão”.",
    "Mineiros acharam companhia no fundo do poço. A família do prefeito pagou pelo lacre.",
    "Os mineiros conversaram com ela por anos, depois a lacraram e foram embora.",
    "Ela só queria companhia. Você lhe disse “Até logo”, e ela dormiu.",
];

pub fn learned(step: u32) -> Option<&'static str> {
    let done = (step as usize).min(TALES.len());
    let regions = TALES[..done].iter().filter(|t| t.finale()).count();
    regions.checked_sub(1).map(|i| LEARNED[i])
}

pub fn needs_bridge(plot: u8, step: u32, accepted: bool) -> bool {
    plot < PLOT && (step > 0 || accepted)
}

pub fn over(step: u32) -> bool {
    step as usize >= TALES.len()
}

pub fn farewell(who: Folk) -> &'static str {
    match who {
        Folk::Merchant => "Ontem gritei meu nome num buraco na areia e só voltou eco. Eco comum, de graça! Quase chorei de alegria.",
        Folk::Smith => "Fiz outra placa para o poço. Uma linha só: “Voltamos”. Ficou torta. Deixei assim.",
        Folk::Fisher => "Levei a vara do meu irmão para pescar. Não peguei nada, e foi a melhor tarde do ano.",
        Folk::Cook => "Sabe o prato a mais na mesa? Continuo pondo. Agora eu sei para quem é.",
        Folk::Witch => "Desço todo mês e bato três vezes na pedra. Ninguém responde. Dormir bem é isso.",
        Folk::Farmer => "O trigo voltou a crescer para o sol! E o poço velho dá a água mais doce da região.",
        Folk::Mayor => "Contei tudo na praça, com o nome da minha família e o meu. Desde então, durmo a noite inteira.",
    }
}

pub fn tale(step: u32) -> Option<&'static Tale> {
    TALES.get(step as usize)
}

impl Tale {
    pub fn need(&self) -> u32 {
        match self.errand {
            Bring(_, n) | Slay(_, n) | Elite(n) | Clear(_, n) | Dive(n) => n,
            Carry(_) | Boss => 1,
        }
    }

    pub fn min_level(&self) -> u32 {
        place_band(self.place).0
    }

    pub fn ends_at(&self) -> Folk {
        match self.errand {
            Carry(to) => to,
            _ => self.giver,
        }
    }

    pub fn finale(&self) -> bool {
        TALES.iter().rfind(|t| t.place == self.place) == Some(self)
    }

    pub fn have(&self, bag: &Bag) -> u32 {
        let n = match self.errand {
            Bring(..) => u32::try_from(bag.item).unwrap_or(u32::MAX),
            Dive(_) => bag.deepest,
            Carry(_) => 1,
            _ => bag.count,
        };
        n.min(self.need())
    }

    pub fn ready(&self, bag: &Bag) -> bool {
        self.have(bag) >= self.need()
    }

    pub fn gain(&self, ev: &Event) -> u32 {
        u32::from(match (self.errand, ev) {
            (Slay(k, _), Event::Killed { kind, .. }) => *kind == k,
            (Elite(_), Event::Killed { elite, place, .. }) => *elite && *place == Some(self.place),
            (Clear(k, _), Event::Opened { kind, place }) => *kind == k && *place == self.place,
            (Boss, Event::BossDown { place }) => *place == self.place,
            _ => false,
        })
    }

    pub fn reward(&self) -> Reward {
        let (lo, hi) = place_band(self.place);
        let level = (lo + hi) / 2;
        let mult = if self.finale() { FINALE_MULT } else { 1 };
        let stones = if self.finale() { 2 } else { 1 };
        Reward {
            xp: zones::base_kill_xp(level) * XP_KILLS * mult,
            gold: zones::kill_gold(level, GOLD_KILLS * mult),
            items: vec![(crate::upgrade::drop_grade(level).item(), stones)],
        }
    }

    pub fn number(&self) -> (usize, usize) {
        let of_place = || TALES.iter().filter(|t| t.place == self.place);
        (of_place().position(|t| t == self).unwrap_or(0) + 1, of_place().count())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::landmarks::REGIONS;

    #[test]
    fn every_region_tells_its_story_and_faces_its_lord() {
        for r in &REGIONS {
            let mine: Vec<&Tale> = TALES.iter().filter(|t| t.place == r.place).collect();
            assert!(mine.len() >= 4, "{}", r.place);
            assert!(mine.last().unwrap().finale() && mine.iter().filter(|t| t.finale()).count() == 1);
            assert_eq!(mine.iter().filter(|t| t.errand == Boss).count(), 1, "{}", r.place);
            assert_eq!(mine[0].number(), (1, mine.len()));
        }
        assert!(TALES.windows(2).all(|w| w[0].min_level() <= w[1].min_level()));
    }

    #[test]
    fn everyone_in_the_village_has_a_part_and_errands_vary() {
        for f in crate::folk::ALL {
            assert!(TALES.iter().any(|t| t.giver == f), "{f:?}");
        }
        let same = TALES.windows(2).filter(|w| std::mem::discriminant(&w[0].errand) == std::mem::discriminant(&w[1].errand)).count();
        assert!(same <= 2, "{same}");
    }

    #[test]
    fn errands_can_be_done_where_the_story_is() {
        use crate::earth::Biome::*;
        for t in &TALES {
            assert!(!t.title.is_empty() && t.ask.chars().count() <= 230 && t.thanks.chars().count() <= 150, "{}", t.title);
            match t.errand {
                Slay(k, n) => {
                    let land = [Grassland, Forest, Desert, Taiga, Tundra, Mountain, Rainforest, PolarIce].into_iter().find(|b| zones::zone_name(*b) == t.place).unwrap();
                    assert!(crate::action_combat::biome_roster(land).contains(&k) && n > 0, "{k}");
                }
                Bring(item, n) => {
                    let known = crate::farming::crop(item).is_some() || crate::fishing::fish(item).is_some() || [cr::MUSHROOM, cr::LEATHER, cr::METAL_PART, cr::GOLD_ORE].contains(&item);
                    assert!(known && n > 0, "{item}");
                }
                Dive(n) => assert!(crate::depths::level_of(n) <= place_band(t.place).1 + 10, "{n}"),
                Carry(to) => assert_ne!(to, t.giver),
                _ => {}
            }
        }
    }

    #[test]
    fn only_the_right_deeds_count() {
        let boar = TALES[0];
        let kill = |kind, elite, place| Event::Killed { kind, elite, level: 3, place };
        assert_eq!((boar.gain(&kill("Boar", false, None)), boar.gain(&kill("Slime", false, None))), (1, 0));
        let last = TALES[3];
        assert_eq!((last.gain(&Event::BossDown { place: "Campos" }), last.gain(&Event::BossDown { place: "Selva" })), (1, 0));
        let elite = TALES.iter().find(|t| matches!(t.errand, Elite(_))).unwrap();
        assert_eq!((elite.gain(&kill("Wolf", true, Some(elite.place))), elite.gain(&kill("Wolf", true, Some("Campos"))), elite.gain(&kill("Wolf", false, Some(elite.place)))), (1, 0, 0));
    }

    #[test]
    fn progress_comes_from_the_bag_the_depths_or_the_count() {
        let bring = TALES[1];
        assert!(!bring.ready(&Bag { item: 5, count: 99, deepest: 99 }) && bring.ready(&Bag { item: 6, ..Bag::default() }));
        let dive = TALES.iter().find(|t| matches!(t.errand, Dive(_))).unwrap();
        assert!(dive.ready(&Bag { deepest: 5, ..Bag::default() }) && !dive.ready(&Bag { deepest: 4, count: 9, item: 9 }));
        assert!(TALES[2].ready(&Bag::default()));
        assert_eq!(TALES[2].ends_at(), Folk::Witch);
        assert_eq!(TALES[0].have(&Bag { count: 50, ..Bag::default() }), TALES[0].need());
    }

    #[test]
    fn the_last_part_is_faced_below() {
        let last = TALES[TALES.len() - 1];
        let Dive(floor) = last.errand else { panic!("{:?}", last.errand) };
        assert!(crate::depths::is_boss(floor) && last.finale());
        assert!(TALES.iter().filter_map(|t| if let Dive(n) = t.errand { Some(n) } else { None }).is_sorted());
    }

    #[test]
    fn each_region_adds_one_thing_you_know() {
        assert_eq!((learned(0), learned(3)), (None, None));
        let all: Vec<_> = (0..=32).filter_map(learned).collect();
        let mut kinds = all.clone();
        kinds.dedup();
        assert_eq!(kinds, LEARNED);
        assert_eq!(learned(99), Some(LEARNED[7]));
        assert!(LEARNED.iter().all(|l| l.chars().count() <= 100));
    }

    #[test]
    fn only_who_began_the_old_story_needs_the_bridge() {
        assert!(!needs_bridge(0, 0, false) && !needs_bridge(PLOT, 9, true));
        assert!(needs_bridge(0, 0, true) && needs_bridge(0, 12, false) && needs_bridge(0, 32, false));
    }

    #[test]
    fn everyone_says_goodbye_in_their_own_words() {
        let all: std::collections::HashSet<_> = crate::folk::ALL.into_iter().map(farewell).collect();
        assert_eq!(all.len(), crate::folk::ALL.len());
        assert!(all.iter().all(|l| l.chars().count() <= 130));
        assert!(over(32) && !over(31));
    }

    #[test]
    fn nothing_is_left_of_the_old_star() {
        for t in &TALES {
            for text in [t.title, t.ask, t.thanks] {
                assert!(!text.to_lowercase().contains("estrela"), "{text}");
            }
        }
    }

    #[test]
    fn rewards_grow_and_the_finale_pays_double() {
        let gold: Vec<u64> = TALES.iter().filter(|t| t.finale()).map(|t| t.reward().gold).collect();
        assert!(gold.windows(2).all(|w| w[0] <= w[1]), "{gold:?}");
        assert!(TALES[3].reward().gold > TALES[2].reward().gold);
        assert!(TALES.iter().all(|t| t.reward().xp > 0 && !t.reward().items.is_empty()));
    }
}
