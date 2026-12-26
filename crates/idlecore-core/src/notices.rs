use std::fmt::Display;

pub const MARK: char = '#';
const SPLIT: char = '|';
pub const UNKNOWN: &str = "Não foi possível fazer isso agora";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Notice {
    pub code: &'static str,
    pub text: &'static str,
}

macro_rules! notices {
    ($($name:ident = $code:literal, $text:literal;)*) => {
        $(pub const $name: Notice = Notice { code: $code, text: $text };)*
        pub const ALL: &[Notice] = &[$($name),*];
    };
}

notices! {
    ENTER_FIRST = "enter_first", "Entre no jogo primeiro";
    ENTER_STEAM = "enter_steam", "Entre com a Steam para jogar";
    STEAM_REFUSED = "steam_refused", "Login da Steam inválido";
    NAME_TAKEN = "name_taken", "O nome {0} já está em uso";
    ACCOUNT_CLOSING = "account_closing", "Esta conta está sendo apagada";
    ACCOUNT_NAME = "account_name", "Digite o nome do seu personagem para apagar a conta";
    ACCOUNT_FIGHT = "account_fight", "Saia do combate antes de apagar a conta";
    ADMINS_ONLY = "admins_only", "Só administradores podem fazer isso";
    JOB_UNKNOWN = "job_unknown", "Não existe o trabalho {0}";
    NO_PLAYER = "no_player", "Jogador não encontrado";
    DEAD = "dead", "Você está caído, aguarde";
    TOO_FAR = "too_far", "Longe demais";
    WAIT = "wait", "Espere um instante";
    GOLD_SHORT = "gold_short", "Ouro insuficiente: precisa de {0}";
    ITEM_SHORT = "item_short", "Falta {0:item}: precisa de {1}";
    NOT_YOURS = "not_yours", "Esse item não é seu";
    EXISTEM_BOTS = "existem_bots", "Já existem {0} bots";
    DEPOSIT_ONE = "deposit_one", "Guarde pelo menos um item";
    CHEST_GONE = "chest_gone", "Esse baú não existe mais";
    CHEST_OWNER = "chest_owner", "Só o dono pode usar este baú";
    CHEST_FULL = "chest_full", "O baú está cheio";
    MATERIALS_SHORT = "materials_short", "Materiais insuficientes";
    WITHDRAW_ONE = "withdraw_one", "Retire pelo menos um item";
    CHEST_LACKS = "chest_lacks", "O baú não tem esse item";
    CHEST_FEWER = "chest_fewer", "O baú não tem essa quantidade";
    DIRECAO_INVALIDA = "direcao_invalida", "Direção inválida";
    ATTACK_WAIT = "attack_wait", "Golpe ainda recarregando";
    WEAPON_GONE = "weapon_gone", "Você não tem mais essa arma";
    CRAFT_MORE = "craft_more", "Sem {0:item}: crie mais na bancada";
    NO_ESQUIVAR_NADANDO = "no_esquivar_nadando", "Não dá para esquivar nadando";
    DODGE_WAIT = "dodge_wait", "Esquiva ainda recarregando";
    WEAPON_UNKNOWN = "weapon_unknown", "Arma desconhecida";
    NO_TEM_ARMA_CRIE_MESA = "no_tem_arma_crie_mesa", "Você não tem essa arma — crie na mesa de crafting";
    NENHUMA_ESTRELA_ACESA = "nenhuma_estrela_acesa", "Nenhuma estrela acesa";
    APAGAR_ESTRELAS_CUSTA = "apagar_estrelas_custa", "Apagar as estrelas custa {0} de ouro";
    FENDA_FOI_FECHADA = "fenda_foi_fechada", "Essa fenda já foi fechada";
    NO_ITEM = "no_item", "Esse item não existe mais";
    REQUER_PONTOS = "requer_pontos", "Requer {0} pontos de purificação (você tem {1})";
    OWNED = "owned", "Você já tem isso";
    RECEITA_DESCONHECIDA = "receita_desconhecida", "Receita desconhecida";
    NO_CONHECE_RECEITA = "no_conhece_receita", "Você ainda não conhece essa receita";
    FALTAM_MATERIAIS = "faltam_materiais", "Faltam materiais para copiar esta receita";
    NO_PERGAMINHO_RECEITA = "no_pergaminho_receita", "Isso não é um pergaminho de receita";
    NO_TEM_PERGAMINHO = "no_tem_pergaminho", "Você não tem esse pergaminho";
    CONHECE = "conhece", "Você já conhece {0}";
    NO_DESCOBRIU_RECEITA = "no_descobriu_receita", "Você ainda não descobriu essa receita";
    REQUER_NIVEL = "requer_nivel", "Requer nível {0}";
    ESTAR_PERTO = "estar_perto", "Precisa estar perto de uma {0}";
    REQUER_NIVEL_TEM = "requer_nivel_tem", "Requer {0} nível {1} (você tem {2})";
    NO_ITEM_ESTACAO = "no_item_estacao", "Esse item não é uma estação";
    FOI_COLETADO = "foi_coletado", "Já foi coletado";
    NADA_COLETAR = "nada_coletar", "Nada para coletar";
    NO_HA_ARVORE_AQUI = "no_ha_arvore_aqui", "Não há árvore aqui";
    SO_SOBROU_TOCO = "so_sobrou_toco", "Só sobrou o toco";
    NO_ITEM_USADO = "no_item_usado", "Esse item não pode ser usado";
    SEM = "sem", "Sem {0:item}";
    ENTRE_CAVERNA_DESCER = "entre_caverna_descer", "Entre em uma caverna para descer";
    PROFUNDEZAS_ESTAO = "profundezas_estao", "As profundezas estão cheias. Tente de novo em instantes";
    NO_PROFUNDEZAS = "no_profundezas", "Você não está nas profundezas";
    DESCIDA_TERMINOU = "descida_terminou", "A descida terminou";
    DERROTE_TODOS_MONSTROS = "derrote_todos_monstros", "Derrote todos os monstros deste andar primeiro";
    CHEGUE_PERTO_ESCADARIA = "chegue_perto_escadaria", "Chegue perto da escadaria";
    NO_SAIR_COMBATE = "no_sair_combate", "Não dá para sair em combate";
    PA_CAVAR_AQUI = "pa_cavar_aqui", "Precisa de uma pá para cavar aqui";
    NO_HA_NADA_CAVAR_AQUI = "no_ha_nada_cavar_aqui", "Não há nada para cavar aqui";
    CHEGUE_PERTO_ANIMAL = "chegue_perto_animal", "Chegue mais perto do animal";
    NO_ANIMAL = "no_animal", "Isso não é um animal";
    NO_TEM = "no_tem", "Você não tem: {0}";
    CRIA_ANIMAIS = "cria_animais", "Você já cria {0} animais. Galinheiro, celeiro e estábulo por perto abrem mais espaço";
    COLOQUE_ANIMAL_PERTO = "coloque_animal_perto", "Coloque o animal perto de uma construção sua";
    ANIMAL_ESPACO_LIVRE = "animal_espaco_livre", "O animal precisa de um espaço livre";
    NO_ANIMAL_ENCONTRADO = "no_animal_encontrado", "Animal não encontrado";
    ANIMAL_OUTRA_PESSOA = "animal_outra_pessoa", "Esse animal é de outra pessoa";
    ANIMAL_DESCONHECIDO = "animal_desconhecido", "Animal desconhecido";
    VARA_PESCA = "vara_pesca", "Precisa de uma Vara de pesca";
    LONGE_DEMAIS_AGUA = "longe_demais_agua", "Longe demais da água";
    JOGUE_LINHA_AGUA = "jogue_linha_agua", "Jogue a linha na água";
    NENHUMA_LINHA_AGUA = "nenhuma_linha_agua", "Nenhuma linha na água";
    PUXOU_CEDO_DEMAIS = "puxou_cedo_demais", "Puxou cedo demais";
    PEIXE_ESCAPOU = "peixe_escapou", "O peixe escapou";
    LONGE_DEMAIS_CONSTRUIR = "longe_demais_construir", "Longe demais para construir";
    CORTE_ARVORE_PRIMEIRO = "corte_arvore_primeiro", "Corte a árvore primeiro";
    PECA_DESCONHECIDA = "peca_desconhecida", "Peça desconhecida";
    FALTAM_MATERIAIS_PECA = "faltam_materiais_peca", "Faltam materiais para essa peça";
    CAMADA_INVALIDA = "camada_invalida", "Camada inválida";
    NO_HA_NADA_REMOVER = "no_ha_nada_remover", "Não há nada para remover aqui";
    NO_HA_NADA_AQUI = "no_ha_nada_aqui", "Não há nada aqui";
    CONSTRUCAO_OUTRO = "construcao_outro", "Essa construção é de outro jogador";
    NO_HA_CAMA_AQUI = "no_ha_cama_aqui", "Não há cama aqui";
    LONGE_DEMAIS_CAMA = "longe_demais_cama", "Longe demais da cama";
    NO_DORMIR_COMBATE = "no_dormir_combate", "Não dá para dormir em combate";
    CAMA_ESTAR_DENTRO = "cama_estar_dentro", "A cama precisa estar dentro de um cômodo";
    NO_GAINS = "no_gains", "Nada para receber agora";
    NO_PLACE = "no_place", "Esse lugar não existe";
    HOE_NEEDED = "hoe_needed", "Precisa de uma enxada para arar a terra";
    CANNOT_TILL = "cannot_till", "Não dá para arar este tipo de terreno";
    EXISTE_CONSTRUCAO_AQUI = "existe_construcao_aqui", "Já existe uma construção aqui";
    TILLED = "tilled", "Esta terra já está arada";
    TILL_FIRST = "till_first", "Are a terra primeiro com uma enxada";
    NOT_TILLED = "not_tilled", "A terra não está arada: use uma enxada primeiro";
    PLANTED = "planted", "Já há algo plantado aqui";
    NO_PLOT_TILL = "no_plot_till", "Não há canteiro aqui: are a terra primeiro";
    NOTHING_TO_WATER = "nothing_to_water", "Não há nada plantado aqui para regar";
    NO_PLOT = "no_plot", "Não há canteiro aqui";
    NOTHING_TO_HARVEST = "nothing_to_harvest", "Não há nada plantado aqui para colher";
    CROP_THIRSTY = "crop_thirsty", "Esta plantação precisa de água para crescer";
    STILL_GROWING = "still_growing", "Ainda está crescendo: faltam {0} s";
    NOT_YOUR_PLANT = "not_your_plant", "Só quem plantou pode colher";
    TERRENO_OUTRO_JOGADOR = "terreno_outro_jogador", "Este terreno é de outro jogador";
    PRECO_MUDOU_CONFIRA = "preco_mudou_confira", "O preço mudou: confira e compre de novo";
    AVISO_FOI_LIDO = "aviso_foi_lido", "Esse aviso já foi lido";
    NO_AVISO = "no_aviso", "Esse aviso não é seu";
    ITEM_TRAVADO_DESTRAVE = "item_travado_destrave", "Item travado: destrave antes de desmontar";
    NO_PRODUZ_NADA = "no_produz_nada", "Isso não produz nada";
    CHEGUE_PERTO = "chegue_perto", "Chegue mais perto";
    ALREADY_TAKEN = "already_taken", "Isso já foi levado";
    NO_ARVORE_TEM_GRAVETOS = "no_arvore_tem_gravetos", "Esta árvore não tem mais gravetos — use um machado para derrubá-la";
    NOT_GATHERABLE = "not_gatherable", "Isso não pode ser coletado";
    NO_AQUI = "no_aqui", "Isto não está mais aqui";
    NO_RECOLHIDO = "no_recolhido", "Isto não pode ser recolhido";
    CHEGUE_PERTO_RECOLHER = "chegue_perto_recolher", "Chegue mais perto para recolher";
    SO_QUEM_COLOCOU = "so_quem_colocou", "Só quem colocou pode recolher";
    OUTSIDE_AREA = "outside_area", "Fora da área selecionada";
    NO_CONSTRUIR_NUM_LUGAR = "no_construir_num_lugar", "Não dá para construir num lugar antigo";
    SPOT_TAKEN = "spot_taken", "Este espaço já está ocupado";
    NO_GROW = "no_grow", "Isso não cresce neste tipo de terreno";
    NO_PLANTAR_DENTRO_VILA = "no_plantar_dentro_vila", "Não dá para plantar dentro da vila";
    TERRA_ARADA_SEMENTES = "terra_arada_sementes", "Terra arada é para sementes de plantação";
    PLACE_FULL = "place_full", "Este lugar está cheio";
    NO_SEEDS = "no_seeds", "Sem sementes: corte capim alto para achar";
    SEM_FIBRA_COLETE_GRAMA = "sem_fibra_colete_grama", "Sem fibra — colete grama primeiro";
    NO_CONSTRUIR_AGUA = "no_construir_agua", "Não dá para construir na água";
    NO_CONVIDAR_SI_MESMO = "no_convidar_si_mesmo", "Você não pode convidar a si mesmo";
    NO_JOGADOR_ONLINE = "no_jogador_online", "Esse jogador não está online";
    NO_JOGADOR_RECEBER = "no_jogador_receber", "Esse jogador não pode receber convites agora";
    CHEGUE_PERTO_CONVIDAR = "chegue_perto_convidar", "Chegue mais perto para convidar";
    VOCES_ESTAO_MESMO = "voces_estao_mesmo", "Vocês já estão no mesmo grupo";
    OUTRO_GRUPO = "outro_grupo", "{0} já está em outro grupo";
    GRUPO_CHEIO = "grupo_cheio", "Seu grupo está cheio";
    CONVITE_EXPIROU = "convite_expirou", "O convite expirou";
    GRUPO_CHEIO_B = "grupo_cheio_b", "O grupo está cheio";
    NO_GRUPO = "no_grupo", "Você não está em um grupo";
    SO_REVIVER_COLEGAS = "so_reviver_colegas", "Só dá para reviver colegas do grupo";
    NO_COLEGA_CAIDO = "no_colega_caido", "Seu colega não está caído";
    CHEGUE_PERTO_REVIVER = "chegue_perto_reviver", "Chegue mais perto para reviver";
    FALE_FAZENDEIRA_VILA = "fale_fazendeira_vila", "Fale com a fazendeira de uma vila";
    BICHO_DESCONHECIDO = "bicho_desconhecido", "Bicho desconhecido";
    USE_NOME_ATE_16_LETRAS = "use_nome_ate_16_letras", "Use um nome de até 16 letras";
    COMPANHEIRO = "companheiro", "Esse já é o seu companheiro";
    NO_TEM_BICHO = "no_tem_bicho", "Você ainda não tem um bicho";
    CHAME_BICHO_PRIMEIRO = "chame_bicho_primeiro", "Chame o seu bicho primeiro";
    NENHUM_TALENTO = "nenhum_talento", "Nenhum talento escolhido";
    REFAZER_TALENTOS_CUSTA = "refazer_talentos_custa", "Refazer os talentos custa {0} de ouro";
    DIARIO_VAZIO = "diario_vazio", "Diário vazio";
    RECOMPENSA_FOI = "recompensa_foi", "Essa recompensa já foi recebida";
    TERMINOU_HISTORIA = "terminou_historia", "Você já terminou a história";
    FALTAM_OBJETIVOS_NESTE = "faltam_objetivos_neste", "Ainda faltam objetivos neste capítulo";
    TAREFAS_HOJE_MUDARAM = "tarefas_hoje_mudaram", "As tarefas de hoje já mudaram";
    TAREFA_DESCONHECIDA = "tarefa_desconhecida", "Tarefa desconhecida";
    NO_TAREFA_TERMINOU = "no_tarefa_terminou", "Essa tarefa ainda não terminou";
    TROCOU_TAREFA_HOJE = "trocou_tarefa_hoje", "Você já trocou uma tarefa hoje";
    TAREFA_PRONTA = "tarefa_pronta", "Essa tarefa já está pronta";
    NO_HA_OUTRA_TAREFA = "no_ha_outra_tarefa", "Não há outra tarefa para você hoje";
    COLECAO_INDISPONIVEL = "colecao_indisponivel", "Coleção indisponível";
    COLECAO_DESCONHECIDA = "colecao_desconhecida", "Coleção desconhecida";
    BONUS = "bonus", "Esse bônus já é seu";
    FALTAM_DESCOBERTAS = "faltam_descobertas", "Ainda faltam descobertas nesta coleção";
    TERRENO_INVALIDO = "terreno_invalido", "Terreno inválido";
    PERGAMINHO_TRAVADO = "pergaminho_travado", "Pergaminho travado: destrave antes de anunciar";
    ANUNCIO_FOI_VENDIDO = "anuncio_foi_vendido", "Esse anúncio já foi vendido";
    ANUNCIO = "anuncio", "Esse anúncio é seu";
    NO_TEM_EQUIPAMENTO = "no_tem_equipamento", "Você não tem esse equipamento";
    MOCHILA_EQUIPAMENTOS = "mochila_equipamentos", "Sua mochila de equipamentos está cheia";
    NO_ANUNCIO_EXISTE = "no_anuncio_existe", "Esse anúncio não existe mais";
    NO_ANUNCIO = "no_anuncio", "Esse anúncio não é seu";
    NO_VENDA = "no_venda", "Isso não está à venda";
    QUEM_VENDE = "quem_vende", "Quem vende isso é: {0}";
    ESTAR_VILA = "estar_vila", "Você precisa estar em uma vila";
    NINGUEM_COMPRA_AQUI = "ninguem_compra_aqui", "Ninguém compra isso por aqui";
    QUEM_COMPRA = "quem_compra", "Quem compra isso é: {0}";
    VENDA_VEZ = "venda_vez", "Venda de 1 a {0} por vez";
    NO_TEM_QUANTIDADE = "no_tem_quantidade", "Você não tem essa quantidade";
    CONHECE_TODAS_VILAS = "conhece_todas_vilas", "Você já conhece todas as vilas";
    NO_BARCO_CONSEGUE_SAIR = "no_barco_consegue_sair", "O barco não consegue sair agora";
    NO_VISITOU_NENHUMA = "no_visitou_nenhuma", "Você ainda não visitou nenhuma vila";
    VILA_CHEIA_AGORA = "vila_cheia_agora", "A vila está cheia agora";
    NO_TEM_PERGAMINHO_B = "no_tem_pergaminho_b", "Você não tem um pergaminho de retorno";
    SANTUARIO_DESCONHECIDO = "santuario_desconhecido", "Santuário desconhecido";
    SANTUARIO_BLOQUEADO = "santuario_bloqueado", "O santuário está bloqueado agora";
    NO_HA_BAU_AQUI = "no_ha_bau_aqui", "Não há baú aqui";
    LONGE_DEMAIS_BAU = "longe_demais_bau", "Longe demais do baú";
    DERROTE_GUARDIOES = "derrote_guardioes", "Derrote os guardiões primeiro";
    LUGAR_DESCONHECIDO = "lugar_desconhecido", "Lugar desconhecido";
    ABRIU_BAU_VOLTE_AMANHA = "abriu_bau_volte_amanha", "Você já abriu este baú. Volte amanhã";
    ESPACO_HABILIDADE = "espaco_habilidade", "Espaço de habilidade inválido";
    NOME = "nome", "Esse já é o seu nome";
    TROCAR_NOME_NOVO = "trocar_nome_novo", "Você pode trocar de nome de novo em {0} dias";
    TROQUE_PERSONAGEM_ABA = "troque_personagem_aba", "Troque de personagem na aba Amigos";
    ESCREVA_ALGO_ANTES = "escreva_algo_antes", "Escreva algo antes de enviar";
    ESPERE_POUCO_FALAR = "espere_pouco_falar", "Espere um pouco para falar de novo";
    CANAL_DESCONHECIDO = "canal_desconhecido", "Canal desconhecido";
    JOGADOR = "jogador", "Esse jogador é você";
    AMIGO = "amigo", "{0} já é seu amigo";
    PEDIDO_FOI_ENVIADO = "pedido_foi_enviado", "Seu pedido já foi enviado";
    SILENCIOU_JOGADOR = "silenciou_jogador", "Você silenciou esse jogador";
    LISTA_AMIGOS_CHEIA = "lista_amigos_cheia", "Sua lista de amigos está cheia";
    NO_JOGADOR_RECEBER_B = "no_jogador_receber_b", "Esse jogador não pode receber pedidos agora";
    LISTA_SILENCIADOS = "lista_silenciados", "Sua lista de silenciados está cheia";
    NO_TEM_ITEM = "no_tem_item", "Você não tem esse item";
    MATERIAL_MUDOU_TENTE = "material_mudou_tente", "O material mudou, tente de novo";
    NO_BAU_AGUENTA_TANTO = "no_bau_aguenta_tanto", "O baú não aguenta tanto";
    NADA_GUARDAR_AQUI = "nada_guardar_aqui", "Nada para guardar aqui";
    MOCHILA_MUDOU_TENTE = "mochila_mudou_tente", "A mochila mudou, tente de novo";
    FALE_QUALQUER_VILA = "fale_qualquer_vila", "Fale com {0} em qualquer vila";
    VIVEU_HISTORIA_ATE_FIM = "viveu_historia_ate_fim", "Você já viveu essa história até o fim";
    HISTORIA_INDISPONIVEL = "historia_indisponivel", "História indisponível";
    ACEITOU_PEDIDO = "aceitou_pedido", "Você já aceitou esse pedido";
    VOLTE_NIVEL = "volte_nivel", "Volte no nível {0}";
    ACEITE_PEDIDO_PRIMEIRO = "aceite_pedido_primeiro", "Aceite o pedido primeiro";
    FALTA_TERMINAR_PEDIDO = "falta_terminar_pedido", "Ainda falta terminar o pedido";
    SO_FUNCIONA_SERVIDOR = "so_funciona_servidor", "Só funciona em um servidor de teste";
    NO_ITEM_ENCONTRADO = "no_item_encontrado", "Item não encontrado";
    MAX_UPGRADE = "max_upgrade", "Já está no máximo (+{0})";
    NEEDS = "needs", "Precisa de {0}";
    MAXIMO = "maximo", "Já está no máximo";
    APRIMORAMENTO = "aprimoramento", "Aprimoramento desconhecido";
    GRAU_ALTO = "grau_alto", "Esse já é o grau mais alto";
    NEEDS_MANY = "needs_many", "Precisa de {0} × {1}";
    CHEGUE_PERTO_MERCADOR = "chegue_perto_mercador", "Chegue perto do mercador da vila";
    NO_CUIDADOS = "no_cuidados", "Isso não precisa de cuidados";
    NO_TEM_B = "no_tem_b", "Você ainda não tem: {0}";
    PERFEITO_ESTADO = "perfeito_estado", "{0} já está em perfeito estado";
    CHEGUE_PERTO_MARGEM = "chegue_perto_margem", "Chegue perto da margem para desembarcar";
    NO_SERVE_MONTARIA = "no_serve_montaria", "Isso não serve de montaria";
    NO_MONTAR_PROFUNDEZAS = "no_montar_profundezas", "Não dá para montar nas profundezas";
    CHEGUE_PERTO_AGUA = "chegue_perto_agua", "Chegue perto da água para embarcar";
    DESEMBARQUE_PRIMEIRO = "desembarque_primeiro", "Desembarque primeiro";
    NO_LUTAR_BARCO = "no_lutar_barco", "Não dá para lutar no barco";
    OBRA_DESCONHECIDA = "obra_desconhecida", "Obra desconhecida";
    OBRAS_PARADAS = "obras_paradas", "Obras paradas: a corrupção tomou uma área vizinha";
    OBRA_COMPLETA = "obra_completa", "Esta obra já está completa";
    MATERIAL_TRAVADO = "material_travado", "Material travado: destrave antes de doar";
    NO_MONUMENTO_FOI = "no_monumento_foi", "O monumento ainda não foi construído";
    RECEBEU_BENCAO_HOJE = "recebeu_bencao_hoje", "Você já recebeu a bênção de hoje";
    KIND_GROWING = "kind_growing", "{0:item} ainda está crescendo: faltam {1} s";
    TOSS_LOCKED = "toss_locked", "Item travado: destrave antes de jogar fora";
    TOSS_WORN = "toss_worn", "Tire a peça antes de jogar fora";
    TOSS_UPGRADED = "toss_upgraded", "Peça aprimorada não pode ser jogada fora: desmonte ou anuncie";
    LIVE_BRIDGE_ONLY = "live_bridge_only", "Só a ponte da live pode fazer isso";
    LIVE_OFF = "live_off", "A live não está ligada";
    LIVE_BAD_ID = "live_bad_id", "Nome do TikTok inválido";
    TOSS_MANY = "toss_many", "Já há muitos itens seus no chão";
}

impl Notice {
    pub fn wire(self) -> String {
        format!("{MARK}{}", self.code)
    }

    pub fn with(self, params: &[&dyn Display]) -> String {
        params.iter().fold(self.wire(), |line, p| format!("{line}{SPLIT}{}", p.to_string().replace(SPLIT, "/")))
    }
}

impl From<Notice> for String {
    fn from(n: Notice) -> String {
        n.wire()
    }
}

pub fn parse(line: &str) -> Option<(&str, Vec<&str>)> {
    let mut parts = line.strip_prefix(MARK)?.split(SPLIT);
    let code = parts.next().filter(|c| !c.is_empty() && c.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'))?;
    Some((code, parts.collect()))
}

pub fn is(line: &str, notice: Notice) -> bool {
    parse(line).is_some_and(|(code, _)| code == notice.code)
}

fn fill(text: &str, params: &[&str], item: &dyn Fn(&str) -> String) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, tail)) = rest.split_once('{') {
        out.push_str(before);
        let Some((slot, after)) = tail.split_once('}') else {
            rest = tail;
            break;
        };
        let (at, kind) = slot.split_once(':').unwrap_or((slot, ""));
        let value = at.parse::<usize>().ok().and_then(|i| params.get(i)).copied().unwrap_or("?");
        out.push_str(&if kind == "item" { item(value) } else { value.to_string() });
        rest = after;
    }
    out + rest
}

pub fn text_with(line: &str, item: &dyn Fn(&str) -> String) -> String {
    let Some((code, params)) = parse(line) else { return line.to_string() };
    ALL.iter().find(|n| n.code == code).map_or_else(|| UNKNOWN.to_string(), |n| fill(n.text, &params, item))
}

pub fn text(line: &str) -> String {
    text_with(line, &str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_becomes_the_portuguese_text() {
        assert_eq!(ENTER_FIRST.wire(), "#enter_first");
        assert_eq!(text("#enter_first"), "Entre no jogo primeiro");
        assert_eq!(GOLD_SHORT.with(&[&50]), "#gold_short|50");
        assert_eq!(text(&GOLD_SHORT.with(&[&50])), "Ouro insuficiente: precisa de 50");
    }

    #[test]
    fn items_get_their_shown_name() {
        let line = ITEM_SHORT.with(&[&"Wood", &3]);
        assert_eq!(text_with(&line, &|i| if i == "Wood" { "Madeira".into() } else { i.into() }), "Falta Madeira: precisa de 3");
        assert_eq!(text(&line), "Falta Wood: precisa de 3");
    }

    #[test]
    fn plain_text_passes_untouched() {
        for line in ["Baú trancado", "", "Insufficient gold (need 5, have 1)", "# título", "#", "#Ana|2"] {
            assert_eq!(text(line), line);
        }
    }

    #[test]
    fn a_code_from_a_newer_server_is_never_shown_raw() {
        assert_eq!(text("#brand_new|7"), UNKNOWN);
        assert_eq!(text("#gold_short"), "Ouro insuficiente: precisa de ?");
        assert_eq!(text("#dead|extra"), DEAD.text);
    }

    #[test]
    fn a_parameter_cannot_break_the_line() {
        assert_eq!(text(&NAME_TAKEN.with(&[&"a|b{1}"])), "O nome a/b{1} já está em uso");
    }

    #[test]
    fn errors_turn_into_codes_by_themselves() {
        fn refuse() -> Result<(), String> {
            None.ok_or(DEAD)?
        }
        assert_eq!(refuse(), Err("#dead".to_string()));
        assert!(is("#gold_short|3", GOLD_SHORT) && !is("#gold_short|3", DEAD) && !is("dead", DEAD));
    }

    #[test]
    fn every_text_is_in_portuguese() {
        for n in ALL {
            let words: Vec<&str> = n.text.split_whitespace().collect();
            assert!(!words.iter().any(|w| ["the", "not", "your", "here", "is", "already", "cannot", "to"].contains(w)), "{}", n.text);
        }
    }

    #[test]
    fn codes_are_short_unique_and_well_formed() {
        for (i, n) in ALL.iter().enumerate() {
            assert!(n.code.len() <= 24 && parse(&n.wire()).is_some(), "{}", n.code);
            assert!(ALL[..i].iter().all(|o| o.code != n.code), "{}", n.code);
            assert!(!n.text.ends_with('.') && n.text.matches('{').count() == n.text.matches('}').count(), "{}", n.code);
        }
    }
}
