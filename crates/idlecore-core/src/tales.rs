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
        ask: "Uma estrela caiu e se partiu em oito pedaços, um em cada região. Desde então os bichos andam bravos. Comece pequeno: espante os javalis das plantações.",
        thanks: "Agora dá para colher em paz. Você leva jeito para isso.",
        errand: Slay("Boar", 5),
    },
    Tale {
        place: "Campos",
        giver: Folk::Farmer,
        title: "Fome não espera",
        ask: "Os javalis comeram metade da colheita. Traga trigo para eu fazer a massa do pão da vila toda.",
        thanks: "Trigo bom! Quem planta nesta terra nunca passa fome.",
        errand: Bring("Wheat", 6),
    },
    Tale {
        place: "Campos",
        giver: Folk::Smith,
        title: "Recado para a bruxa",
        ask: "Achei um caco brilhante num arado quebrado. Ferro ele não é. Leve à bruxa e veja o que ela diz.",
        thanks: "Isto é poeira da estrela! O pedaço dos Campos está com o Rei Gosma. Foi por isso que ele cresceu tanto.",
        errand: Carry(Folk::Witch),
    },
    Tale {
        place: "Campos",
        giver: Folk::Mayor,
        title: "A coroa do Rei Gosma",
        ask: "Então o rei engoliu um pedaço da estrela. Vá ao covil dele nos Campos e acabe com esse reinado.",
        thanks: "O Âmbar dos Campos! Ele ainda está morno. Faltam sete pedaços.",
        errand: Boss,
    },
    Tale {
        place: "Floresta",
        giver: Folk::Cook,
        title: "Sopa de sombra",
        ask: "Os cogumelos da Floresta começaram a andar. Os que ficam parados ainda dão boa sopa. Traga alguns.",
        thanks: "Perfeitos. E nenhum deles tentou fugir da panela!",
        errand: Bring(cr::MUSHROOM, 12),
    },
    Tale {
        place: "Floresta",
        giver: Folk::Witch,
        title: "O uivo da noite",
        ask: "Ouço lobos onde antes só havia coruja. A luz da estrela deixou os olhos deles vermelhos. Diminua essa matilha.",
        thanks: "A mata ficou quieta de novo. Quieta até demais...",
        errand: Slay("Wolf", 10),
    },
    Tale {
        place: "Floresta",
        giver: Folk::Smith,
        title: "Boca de caverna",
        ask: "O brilho da estrela escorre pelas cavernas da Floresta. Limpe uma, abra o baú e me conte o que viu.",
        thanks: "Raízes brilhando em verde? Então o Ancião está puxando a força da estrela pela terra.",
        errand: Clear(SiteKind::Cave, 1),
    },
    Tale {
        place: "Floresta",
        giver: Folk::Witch,
        title: "O Ancião que esqueceu",
        ask: "Ele já foi guardião da mata e me ensinou as primeiras poções. A estrela apagou a memória dele. Dê descanso ao Ancião dos Cogumelos.",
        thanks: "Obrigada. Guarde a Esmeralda com cuidado. Era dele, e agora é sua.",
        errand: Boss,
    },
    Tale {
        place: "Deserto",
        giver: Folk::Merchant,
        title: "Rota fechada",
        ask: "Piratas sem navio tomaram o Deserto. Já perdi duas caravanas. Abra caminho para mim, sim?",
        thanks: "Minhas carroças passaram! Só faltou o vento ajudar.",
        errand: Slay("Pirate", 14),
    },
    Tale {
        place: "Deserto",
        giver: Folk::Merchant,
        title: "Mapa por um preço",
        ask: "Um dos piratas vendia mapas das ruínas. Ele aceita metal em troca. Eu entrego por você.",
        thanks: "Negócio fechado. O mapa mostra oito salas, e uma delas ainda está acesa.",
        errand: Bring(cr::METAL_PART, 10),
    },
    Tale {
        place: "Deserto",
        giver: Folk::Mayor,
        title: "A sala acesa",
        ask: "Quem construiu as ruínas do Deserto já sabia da estrela. Limpe duas delas e abra os baús.",
        thanks: "As paredes contam tudo: a estrela não caiu por acaso. Algo lá embaixo a puxou.",
        errand: Clear(SiteKind::Ruin, 2),
    },
    Tale {
        place: "Deserto",
        giver: Folk::Smith,
        title: "Pavio curto",
        ask: "O Bombardeiro das Dunas usa o vidro da estrela como espoleta. Se ele acertar a conta, adeus Deserto. Chegue antes.",
        thanks: "Vidro do Deserto, e inteiro! Você tem mãos firmes.",
        errand: Boss,
    },
    Tale {
        place: "Taiga",
        giver: Folk::Fisher,
        title: "Peixe para o inverno",
        ask: "O frio vem aí e o rio da Taiga está cheio de trutas-tigre. Traga duas e eu conto o que ouvi do caçador.",
        thanks: "Que beleza. O caçador? Era meu irmão de pesca. Ele seguiu uma luz na neve e não voltou igual.",
        errand: Bring("Tiger Trout", 2),
    },
    Tale {
        place: "Taiga",
        giver: Folk::Fisher,
        title: "Os olhos do bando",
        ask: "Os corvos avisam o caçador quando alguém chega perto. Derrube os olhos dele primeiro.",
        thanks: "Sem corvos, sem aviso. Agora é ele que não vê você chegando.",
        errand: Slay("Crow", 16),
    },
    Tale {
        place: "Taiga",
        giver: Folk::Witch,
        title: "Marcas na neve",
        ask: "O caçador só respeita quem vence os fortes. Derrote os inimigos de elite da Taiga e ele virá até você.",
        thanks: "Ele já fala de você. E isso, vindo dele, é um convite.",
        errand: Elite(6),
    },
    Tale {
        place: "Taiga",
        giver: Folk::Fisher,
        title: "O fim da caçada",
        ask: "Não quero vingança. Só quero que ele pare. Vença o Caçador da Taiga no covil dele.",
        thanks: "Ele sorriu no fim? Então era ele mesmo. Obrigado. De verdade.",
        errand: Boss,
    },
    Tale {
        place: "Tundra",
        giver: Folk::Farmer,
        title: "Raiz de gelo",
        ask: "Nada nasce na Tundra, só beterraba teimosa. Traga algumas: quero criar uma semente que aguente o frio.",
        thanks: "Veja a cor dela! O gelo daqui guarda luz. Luz de estrela.",
        errand: Bring("Beetroot", 10),
    },
    Tale {
        place: "Tundra",
        giver: Folk::Smith,
        title: "Couro de verdade",
        ask: "Para andar no gelo antigo você precisa de forro grosso. Traga couro e eu preparo o seu.",
        thanks: "Pronto. Não é bonito, mas seus dedos vão agradecer.",
        errand: Bring(cr::LEATHER, 30),
    },
    Tale {
        place: "Tundra",
        giver: Folk::Witch,
        title: "Descida ao escuro",
        ask: "As ruínas diziam que algo puxou a estrela. Esse algo mora nas Profundezas. Desça até o quinto andar e escute.",
        thanks: "Você também ouviu? Um coração batendo devagar. Ele quer os pedaços de volta.",
        errand: Dive(5),
    },
    Tale {
        place: "Tundra",
        giver: Folk::Farmer,
        title: "O broto que não dorme",
        ask: "O Broto Glacial cresceu em cima do Gelo Antigo. Colha essa praga antes que ela se espalhe.",
        thanks: "Nunca uma colheita deu tanto trabalho. Faltam três pedaços!",
        errand: Boss,
    },
    Tale {
        place: "Montanhas",
        giver: Folk::Smith,
        title: "Ouro que canta",
        ask: "Perto da ametista, o minério de ouro vibra. Traga um pouco e eu ensino a escutar.",
        thanks: "Ouviu esse zumbido? O Colosso inteiro soa assim quando anda.",
        errand: Bring(cr::GOLD_ORE, 15),
    },
    Tale {
        place: "Montanhas",
        giver: Folk::Mayor,
        title: "Os que curam a pedra",
        ask: "Xamãs goblins mantêm o Colosso de pé, remendando cada rachadura. Tire-os do caminho.",
        thanks: "Sem os xamãs, cada golpe seu vai ficar. Boa.",
        errand: Slay("Goblin Shaman", 14),
    },
    Tale {
        place: "Montanhas",
        giver: Folk::Merchant,
        title: "Passagem alta",
        ask: "Há três covis na serra. Limpe dois para as caravanas poderem cruzar. Pago bem, você sabe.",
        thanks: "Primeira caravana em dez anos! Vou pôr seu nome numa carroça.",
        errand: Clear(SiteKind::Lair, 2),
    },
    Tale {
        place: "Montanhas",
        giver: Folk::Smith,
        title: "Rachar a montanha",
        ask: "O Colosso das Montanhas é só rocha em volta de uma ametista. Bata onde brilha.",
        thanks: "Partiu bem no meio! Fique com a lasca maior.",
        errand: Boss,
    },
    Tale {
        place: "Selva",
        giver: Folk::Cook,
        title: "Banquete na Selva",
        ask: "A Matriarca Rubra perfuma a Selva para confundir visitantes. Meu tempero corta esse cheiro. Traga ervas raras.",
        thanks: "Sinta isso! Nem flor carnívora aguenta.",
        errand: Bring("RareHerb", 6),
    },
    Tale {
        place: "Selva",
        giver: Folk::Farmer,
        title: "Donos do rio",
        ask: "Os hipopótamos bravos fecharam a margem. São lentos, mas uma investida derruba uma casa. Fique de lado!",
        thanks: "A margem está livre, e as crianças voltaram a brincar na água.",
        errand: Slay("Hippo", 14),
    },
    Tale {
        place: "Selva",
        giver: Folk::Witch,
        title: "Mais fundo",
        ask: "O coração das Profundezas acelerou: ele sente os pedaços com você. Desça até o décimo andar e mostre que não tem medo.",
        thanks: "Ele recuou. Pela primeira vez em mil anos, ele recuou.",
        errand: Dive(10),
    },
    Tale {
        place: "Selva",
        giver: Folk::Cook,
        title: "A última flor",
        ask: "A Matriarca guarda o Rubi entre as pétalas. Corte pela raiz e volte para o jantar.",
        thanks: "O Rubi da Selva! Hoje a janta é por conta da casa.",
        errand: Boss,
    },
    Tale {
        place: "Gelo Eterno",
        giver: Folk::Mayor,
        title: "Fim do mapa",
        ask: "Só resta um pedaço, além do último vento. Lá ninguém anda sem ser visto. Vença a elite do Gelo Eterno.",
        thanks: "Eles sabem o seu nome agora. E baixam os olhos quando o ouvem.",
        errand: Elite(12),
    },
    Tale {
        place: "Gelo Eterno",
        giver: Folk::Fisher,
        title: "Isca de luz",
        ask: "Dizem que o peixe glacial engoliu poeira da estrela. Traga um. Preciso ver isso antes de me aposentar.",
        thanks: "Ele brilha no escuro! Vou soltar. Certas coisas não são para a panela.",
        errand: Bring("Glacier Fish", 1),
    },
    Tale {
        place: "Gelo Eterno",
        giver: Folk::Witch,
        title: "O coração embaixo",
        ask: "Antes do Arqueiro, cale o que o comanda. Desça ao décimo quinto andar das Profundezas.",
        thanks: "Silêncio. O coração dormiu. O Arqueiro está sozinho agora.",
        errand: Dive(15),
    },
    Tale {
        place: "Gelo Eterno",
        giver: Folk::Mayor,
        title: "A estrela inteira",
        ask: "O Arqueiro do Gelo Eterno guarda a Safira, o último pedaço. Traga-a para casa e a estrela volta ao céu.",
        thanks: "Os oito pedaços se juntaram na sua mão. Olhe para cima: há uma estrela nova, e ela tem o seu nome.",
        errand: Boss,
    },
];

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
        self.errand == Boss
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
    fn every_region_tells_its_story_and_ends_with_its_boss() {
        for r in &REGIONS {
            let mine: Vec<&Tale> = TALES.iter().filter(|t| t.place == r.place).collect();
            assert!(mine.len() >= 4, "{}", r.place);
            assert!(mine.last().unwrap().finale() && mine.iter().filter(|t| t.finale()).count() == 1);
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
    fn rewards_grow_and_the_finale_pays_double() {
        let gold: Vec<u64> = TALES.iter().filter(|t| t.finale()).map(|t| t.reward().gold).collect();
        assert!(gold.windows(2).all(|w| w[0] <= w[1]), "{gold:?}");
        assert!(TALES[3].reward().gold > TALES[2].reward().gold);
        assert!(TALES.iter().all(|t| t.reward().xp > 0 && !t.reward().items.is_empty()));
    }
}
