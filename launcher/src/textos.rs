//! Textos de la interfaz en los seis idiomas del launcher.

pub const IDIOMAS: [(&str, &str); 6] = [("es", "Español"), ("en", "English"), ("pt", "Português"), ("fr", "Français"), ("de", "Deutsch"), ("ja", "日本語")];

macro_rules! textos {
    ($($clave:ident: $($t:literal),+;)+) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum T { $($clave),+ }
        const TABLA: &[[&str; 6]] = &[$([$($t),+]),+];
    };
}

textos! {
    MarcaSub:
        "Edición Nativa · R5WEA4",
        "Native Edition · R5WEA4",
        "Edição Nativa · R5WEA4",
        "Édition Native · R5WEA4",
        "Native Edition · R5WEA4",
        "ネイティブ版 · R5WEA4";
    NavInicio:
        "Inicio",
        "Home",
        "Início",
        "Accueil",
        "Start",
        "ホーム";
    NavConfig:
        "Configuración",
        "Setup",
        "Configuração",
        "Configuration",
        "Einrichtung",
        "セットアップ";
    NavConstruir:
        "Compilación",
        "Build",
        "Compilação",
        "Compilation",
        "Kompilierung",
        "ビルド";
    NavAvanzado:
        "Avanzado",
        "Advanced",
        "Avançado",
        "Avancé",
        "Erweitert",
        "詳細設定";
    PieCopia:
        "Requiere copia propia",
        "Bring your own copy",
        "Requer cópia própria",
        "Copie personnelle requise",
        "Eigene Kopie erforderlich",
        "正規ソフトが必要";
    PieSin:
        "Sin archivos con copyright",
        "No copyrighted files included",
        "Sem arquivos protegidos",
        "Aucun fichier protégé inclus",
        "Keine geschützten Dateien",
        "著作物ファイルは含みません";
    ConfigJuego:
        "Configuración del Juego",
        "Game Setup",
        "Configuração do Jogo",
        "Configuration du Jeu",
        "Spieleinrichtung",
        "ゲーム設定";
    Jugar:
        "JUGAR",
        "PLAY",
        "JOGAR",
        "JOUER",
        "SPIELEN",
        "プレイ";
    Jugando:
        "EN EJECUCIÓN",
        "RUNNING",
        "EM EXECUÇÃO",
        "EN COURS",
        "LÄUFT",
        "実行中";
    Procesando:
        "PROCESANDO...",
        "PROCESSING...",
        "PROCESSANDO...",
        "TRAITEMENT...",
        "VERARBEITE...",
        "処理中...";
    PrepararJugar:
        "PREPARAR Y JUGAR",
        "PREPARE & PLAY",
        "PREPARAR E JOGAR",
        "PRÉPARER ET JOUER",
        "VORBEREITEN & SPIELEN",
        "準備してプレイ";
    ConfAntetitulo:
        "RECOMPILACIÓN ESTÁTICA NATIVA · VULKAN + AVX2",
        "NATIVE STATIC RECOMPILATION · VULKAN + AVX2",
        "RECOMPILAÇÃO ESTÁTICA NATIVA · VULKAN + AVX2",
        "RECOMPILATION STATIQUE NATIVE · VULKAN + AVX2",
        "NATIVE STATISCHE REKOMPILIERUNG · VULKAN + AVX2",
        "ネイティブ静的リコンパイル · VULKAN + AVX2";
    ConfTitulo:
        "Configuración del Juego",
        "Game Setup",
        "Configuração do Jogo",
        "Configuration du Jeu",
        "Spieleinrichtung",
        "ゲーム設定";
    PildoraOk:
        "R5WEA4 VERIFICADO",
        "R5WEA4 VERIFIED",
        "R5WEA4 VERIFICADO",
        "R5WEA4 VÉRIFIÉ",
        "R5WEA4 VERIFIZIERT",
        "R5WEA4 認証済み";
    PildoraLista:
        "LISTO PARA PREPARAR",
        "READY TO PREPARE",
        "PRONTO PARA PREPARAR",
        "PRÊT À PRÉPARER",
        "BEREIT ZUR VORBEREITUNG",
        "準備可能";
    PildoraFalta:
        "COPIA DEL JUEGO REQUERIDA",
        "GAME COPY REQUIRED",
        "CÓPIA DO JOGO NECESSÁRIA",
        "COPIE DU JEU REQUISE",
        "SPIELKOPIE ERFORDERLICH",
        "ゲームデータが必要";
    CopiaTitulo:
        "1. Copia del Juego Obligatoria (R5WEA4)",
        "1. Required Game Copy (R5WEA4)",
        "1. Cópia Obrigatória do Jogo (R5WEA4)",
        "1. Copie du Jeu Obligatoire (R5WEA4)",
        "1. Erforderliche Spielkopie (R5WEA4)",
        "1. ゲームコピーの指定 (R5WEA4)";
    CopiaNinguna:
        "Ninguna copia seleccionada todavía.",
        "No game copy selected yet.",
        "Nenhuma cópia selecionada ainda.",
        "Aucune copie sélectionnée.",
        "Noch keine Spielkopie ausgewählt.",
        "まだ選択されていません。";
    BotonPreparar:
        "Preparar y Compilar",
        "Prepare & Build",
        "Preparar e Compilar",
        "Préparer et Compiler",
        "Vorbereiten & Bauen",
        "準備してビルド";
    RapidoTitulo:
        "2. Ajustes Rápidos",
        "2. Quick Settings",
        "2. Ajustes Rápidos",
        "2. Réglages Rapides",
        "2. Schnelleinstellungen",
        "2. クイック設定";
    Ventana:
        "Ventana",
        "Windowed",
        "Janela",
        "Fenêtré",
        "Fenster",
        "ウィンドウ";
    Completa:
        "Pantalla Completa",
        "Fullscreen",
        "Tela Cheia",
        "Plein Écran",
        "Vollbild",
        "フルスクリーン";
    HwGpu:
        "GPU Vulkan",
        "Vulkan GPU",
        "GPU Vulkan",
        "GPU Vulkan",
        "Vulkan-GPU",
        "Vulkan GPU";
    HwCpu:
        "Procesador",
        "Processor",
        "Processador",
        "Processeur",
        "Prozessor",
        "CPU";
    HwMonitor:
        "Monitor",
        "Display",
        "Monitor",
        "Écran",
        "Monitor",
        "モニター";
    HwEjecutable:
        "Ejecutable Nativo",
        "Native Runtime",
        "Executável Nativo",
        "Exécutable Natif",
        "Native Runtime",
        "ネイティブ実行ファイル";
    HwListo:
        "Vulkan Listo",
        "Vulkan Ready",
        "Vulkan Pronto",
        "Vulkan Prêt",
        "Vulkan Bereit",
        "Vulkan 準備完了";
    HwPendiente:
        "Pendiente de compilar",
        "Pending build",
        "Aguardando compilação",
        "Compilation requise",
        "Build ausstehend",
        "ビルド未完了";
    ConsAntetitulo:
        "EXTRACCIÓN, RECOMPILACIÓN Y COMPILACIÓN",
        "EXTRACTION, RECOMPILATION & BUILD",
        "EXTRAÇÃO, RECOMPILAÇÃO E COMPILAÇÃO",
        "EXTRACTION, RECOMPILATION ET COMPILATION",
        "EXTRAKTION, REKOMPILIERUNG & BUILD",
        "展開・リコンパイル・ビルド";
    ConsTitulo:
        "Preparación de R5WEA4",
        "R5WEA4 Setup Pipeline",
        "Preparação de R5WEA4",
        "Préparation de R5WEA4",
        "R5WEA4 Vorbereitung",
        "R5WEA4 準備パイプライン";
    ConsTarjeta:
        "Pipeline Automático de 4 Etapas",
        "Automatic 4-Stage Pipeline",
        "Pipeline Automático de 4 Etapas",
        "Pipeline Automatique en 4 Étapes",
        "Automatische 4-Stufen-Pipeline",
        "4段階自動パイプライン";
    Paso1:
        "Paso 1",
        "Step 1",
        "Etapa 1",
        "Étape 1",
        "Schritt 1",
        "ステップ 1";
    Paso2:
        "Paso 2",
        "Step 2",
        "Etapa 2",
        "Étape 2",
        "Schritt 2",
        "ステップ 2";
    Paso3:
        "Paso 3",
        "Step 3",
        "Etapa 3",
        "Étape 3",
        "Schritt 3",
        "ステップ 3";
    Paso4:
        "Paso 4",
        "Step 4",
        "Etapa 4",
        "Étape 4",
        "Schritt 4",
        "ステップ 4";
    EtVerificar:
        "Verificación",
        "Verification",
        "Verificação",
        "Vérification",
        "Prüfung",
        "検証";
    EtTraducir:
        "Recompilación",
        "Recompilation",
        "Recompilação",
        "Recompilation",
        "Rekompilierung",
        "リコンパイル";
    EtCompilar:
        "Compilación PC",
        "PC Build",
        "Compilação PC",
        "Compilation PC",
        "PC-Build",
        "PC ビルド";
    EnEspera:
        "En espera",
        "Waiting",
        "Aguardando",
        "En attente",
        "Wartend",
        "待機中";
    Completado:
        "Completado",
        "Completed",
        "Concluído",
        "Terminé",
        "Fertig",
        "完了";
    ListoPreparar:
        "Listo para preparar.",
        "Ready to prepare.",
        "Pronto para preparar.",
        "Prêt à préparer.",
        "Bereit zur Vorbereitung.",
        "準備完了。";
    EsperandoInicio:
        "Esperando inicio de proceso...",
        "Waiting for process to start...",
        "Aguardando início do processo...",
        "En attente du démarrage...",
        "Warte auf Prozessstart...",
        "処理開始を待機しています...";
    PrepararJuego:
        "Preparar Juego",
        "Prepare Game",
        "Preparar Jogo",
        "Préparer le Jeu",
        "Spiel vorbereiten",
        "ゲームを準備";
    DesdeCero:
        "Recompilar desde cero",
        "Rebuild from scratch",
        "Recompilar do zero",
        "Recompiler de zéro",
        "Neu kompilieren",
        "最初から再ビルド";
    Cancelar:
        "Cancelar",
        "Cancel",
        "Cancelar",
        "Annuler",
        "Abbrechen",
        "キャンセル";
    AvAntetitulo:
        "HERRAMIENTAS Y ENTORNO",
        "TOOLS & ENVIRONMENT",
        "FERRAMENTAS E AMBIENTE",
        "OUTILS ET ENVIRONNEMENT",
        "WERKZEUGE & UMGEBUNG",
        "ツールと環境";
    AvTitulo:
        "Avanzado",
        "Advanced",
        "Avançado",
        "Avancé",
        "Erweitert",
        "詳細設定";
    Nieve:
        "Fondo Animado del Launcher",
        "Animated Launcher Background",
        "Fundo Animado do Launcher",
        "Arrière-plan Animé",
        "Animierter Hintergrund",
        "ランチャー背景アニメーション";
    NieveAyuda:
        "Nieve y niebla invernal en el menú",
        "Winter snow and mist effect",
        "Efeito de neve e névoa invernal",
        "Neige et brume hivernale dans le lanceur",
        "Winterschnee und Nebel im Launcher",
        "雪と霧のエフェクトを表示";
    Consola:
        "Mostrar Consola al Jugar",
        "Show Console When Playing",
        "Mostrar Console ao Jogar",
        "Afficher la Console en Jeu",
        "Konsole beim Spielen anzeigen",
        "プレイ中にコンソールを表示";
    ConsolaAyuda:
        "Útil para diagnóstico avanzado; si está OFF se guarda en game.log",
        "Useful for diagnostics; when OFF logs are saved to game.log",
        "Útil para diagnóstico; se OFF salva em game.log",
        "Utile pour le diagnostic ; si OFF, journalisé dans game.log",
        "Hilfreich für Diagnose; bei OFF wird in game.log protokolliert",
        "診断用（OFF 時は game.log に記録）";
    Archivos:
        "Acceso Directo y Archivos",
        "Shortcuts & Files",
        "Atalho e Arquivos",
        "Raccourci et Fichiers",
        "Verknüpfung & Dateien",
        "ショートカットとファイル";
    Atajo:
        "Crear acceso directo en Escritorio",
        "Create Desktop Shortcut",
        "Criar atalho na Área de Trabalho",
        "Créer un raccourci Bureau",
        "Desktop-Verknüpfung erstellen",
        "デスクトップにショートカットを作成";
    Restablecer:
        "Restablecer ajustes",
        "Reset Settings",
        "Redefinir ajustes",
        "Réinitialiser",
        "Zurücksetzen",
        "設定を初期化";
    LegalTitulo:
        "Aviso Legal (Bring Your Own Game)",
        "Legal Notice (Bring Your Own Game)",
        "Aviso Legal (Bring Your Own Game)",
        "Avis Légal (Bring Your Own Game)",
        "Rechtlicher Hinweis (Bring Your Own Game)",
        "法的通知 (Bring Your Own Game)";
    LegalTexto:
        "Este proyecto no distribuye ni incluye ROMs, ISOs, BIOS ni archivos originales de Konami / Climax Studios. Es obligatorio proporcionar tu propia copia legítima de Silent Hill: Shattered Memories (R5WEA4 · Wii USA).",
        "This project does not distribute ROMs, ISOs, BIOS, or original Konami / Climax Studios assets. You must provide your own legitimate copy of Silent Hill: Shattered Memories (R5WEA4 · Wii USA).",
        "Este projeto não distribui ROMs, ISOs, BIOS nem arquivos originais da Konami / Climax Studios. É obrigatório fornecer sua própria cópia legítima de Silent Hill: Shattered Memories (R5WEA4 · Wii USA).",
        "Ce projet ne distribue ni ROMs, ni ISOs, ni BIOS ni fichiers originaux de Konami / Climax Studios. Vous devez fournir votre propre copie légitime de Silent Hill: Shattered Memories (R5WEA4 · Wii USA).",
        "Dieses Projekt enthält keine ROMs, ISOs, BIOS oder Originaldateien von Konami / Climax Studios. Du musst deine eigene legale Kopie von Silent Hill: Shattered Memories (R5WEA4 · Wii USA) bereitstellen.",
        "本プロジェクトは ROM・ISO・BIOS および Konami / Climax Studios の著作物ファイルを一切配布しません。ご自身の正規 Silent Hill: Shattered Memories (R5WEA4 · Wii 北米版) をご用意ください。";
    EstadoListo:
        "Listo",
        "Ready",
        "Pronto",
        "Prêt",
        "Bereit",
        "準備完了";
    EstadoJugando:
        "Juego en ejecución...",
        "Game running...",
        "Jogo em execução...",
        "Jeu en cours...",
        "Spiel läuft...",
        "ゲーム実行中...";
    SinGuardar:
        "Cambios sin guardar",
        "Unsaved changes",
        "Alterações não salvas",
        "Modifications non enregistrées",
        "Ungespeicherte Änderungen",
        "未保存の変更があります";
    Guardar:
        "Guardar",
        "Save",
        "Salvar",
        "Enregistrer",
        "Speichern",
        "保存";
    VerificaAntes:
        "Debes seleccionar y verificar tu copia de R5WEA4 primero.",
        "You must select and verify your R5WEA4 copy first.",
        "Você precisa selecionar e verificar sua cópia de R5WEA4 primeiro.",
        "Vous devez d'abord sélectionner et vérifier votre copie R5WEA4.",
        "Bitte wähle und prüfe zuerst deine R5WEA4 Kopie.",
        "先に R5WEA4 のコピーを選択・検証してください。";
    VerificadoBien:
        "R5WEA4 verificado correctamente.",
        "R5WEA4 verified successfully.",
        "R5WEA4 verificado com sucesso.",
        "R5WEA4 vérifié avec succès.",
        "R5WEA4 erfolgreich verifiziert.",
        "R5WEA4 の検証に成功しました。";
    SinVulkan:
        "Tu gráfica no ofrece Vulkan. Instala su controlador (NVIDIA, AMD o Intel) para poder jugar.",
        "Your GPU does not offer Vulkan. Install its driver (NVIDIA, AMD or Intel) to play.",
        "Sua placa de vídeo não oferece Vulkan. Instale o driver (NVIDIA, AMD ou Intel) para jogar.",
        "Votre carte graphique n'offre pas Vulkan. Installez son pilote (NVIDIA, AMD ou Intel) pour jouer.",
        "Deine Grafikkarte bietet kein Vulkan. Installiere ihren Treiber (NVIDIA, AMD oder Intel), um zu spielen.",
        "GPUがVulkanに対応していません。プレイするにはドライバー (NVIDIA、AMD、Intel) をインストールしてください。";
    HwSinVulkan:
        "Falta Vulkan",
        "Vulkan missing",
        "Falta Vulkan",
        "Vulkan absent",
        "Vulkan fehlt",
        "Vulkanなし";
    PantallaTitulo:
        "Configuración de pantalla",
        "Display settings",
        "Configurações de tela",
        "Paramètres d'affichage",
        "Anzeigeeinstellungen",
        "ディスプレイ設定";
    PantallaTexto:
        "Dónde y cómo se muestra el juego.",
        "Where and how the game is shown.",
        "Onde e como o jogo é exibido.",
        "Où et comment le jeu s'affiche.",
        "Wo und wie das Spiel angezeigt wird.",
        "ゲームを表示する場所と方法です。";
    MonitorAyuda:
        "En cuál se abre el juego",
        "Where the game opens",
        "Onde o jogo abre",
        "Où s'ouvre le jeu",
        "Wo das Spiel startet",
        "ゲームを開く画面";
    Forma:
        "Relación de aspecto",
        "Aspect ratio",
        "Proporção da tela",
        "Format d'image",
        "Seitenverhältnis",
        "アスペクト比";
    FormaAyuda:
        "Se ve más escenario, sin estirar la imagen",
        "Shows more of the scene without stretching",
        "Mostra mais cenário, sem esticar a imagem",
        "Montre plus de décor, sans étirer l'image",
        "Zeigt mehr Szene, ohne das Bild zu strecken",
        "映像を引き伸ばさず、より広く表示します";
    Pantalla:
        "Modo de ventana",
        "Window mode",
        "Modo de janela",
        "Mode de fenêtre",
        "Fenstermodus",
        "ウィンドウモード";
    Resolucion:
        "Resolución de pantalla",
        "Screen resolution",
        "Resolução da tela",
        "Résolution d'écran",
        "Bildschirmauflösung",
        "画面解像度";
    ResolucionAyuda:
        "Por encima de la de tu monitor, más nitidez y más carga gráfica",
        "Above your monitor's, sharper but heavier on the GPU",
        "Acima da do seu monitor, mais nitidez e mais carga gráfica",
        "Au-delà de celle de l'écran : plus net, mais plus lourd",
        "Über der des Monitors: schärfer, aber fordernder",
        "モニターより高いと鮮明になりますが、負荷も増えます";
    GraficosTitulo:
        "Ajustes gráficos",
        "Graphics settings",
        "Ajustes gráficos",
        "Paramètres graphiques",
        "Grafikeinstellungen",
        "グラフィック設定";
    GraficosTexto:
        "La marca bajo cada barra es el valor original.",
        "The mark under each slider is the original value.",
        "A marca abaixo de cada barra é o valor original.",
        "Le repère sous chaque curseur est la valeur d'origine.",
        "Die Markierung unter jedem Regler ist der Originalwert.",
        "各スライダーの下の印が元の値です。";
    Escala:
        "Escala de renderizado",
        "Render scale",
        "Escala de renderização",
        "Échelle de rendu",
        "Renderskalierung",
        "レンダースケール";
    EscalaAyuda:
        "El juego se renderiza a {0} × {1}",
        "The game renders at {0} × {1}",
        "O jogo é renderizado em {0} × {1}",
        "Le jeu est rendu en {0} × {1}",
        "Das Spiel wird in {0} × {1} gerendert",
        "{0} × {1} で描画します";
    Fps:
        "Límite de FPS",
        "FPS limit",
        "Limite de FPS",
        "Limite de FPS",
        "FPS-Limit",
        "FPS上限";
    FpsAyuda:
        "Hasta dónde puede llegar, si el equipo alcanza. El original es 60",
        "How far it can go, if the computer can. The original is 60",
        "Até onde pode chegar, se o computador aguentar. O original é 60",
        "Le maximum, si l'ordinateur suit. L'original est 60",
        "So hoch wie möglich, wenn der PC es schafft. Original sind 60",
        "PCの性能が許す範囲の上限。元は60です";
    Fov:
        "Campo de visión (FOV)",
        "Field of view (FOV)",
        "Campo de visão (FOV)",
        "Champ de vision (FOV)",
        "Sichtfeld (FOV)",
        "視野角 (FOV)";
    FovAyuda:
        "Grados que se suman a la cámara original",
        "Degrees added to the original camera",
        "Graus somados à câmera original",
        "Degrés ajoutés à la caméra d'origine",
        "Grad zusätzlich zur Originalkamera",
        "元のカメラに加える角度";
    Filtro:
        "Filtro de texturas",
        "Texture filtering",
        "Filtro de texturas",
        "Filtrage des textures",
        "Texturfilterung",
        "テクスチャフィルタリング";
    FiltroAyuda:
        "Anisotrópico 16x: suelos y paredes más nítidos a lo lejos",
        "Anisotropic 16x: sharper floors and walls in the distance",
        "Anisotrópico 16x: pisos e paredes mais nítidos à distância",
        "Anisotrope 16x : sols et murs plus nets au loin",
        "Anisotrop 16x: schärfere Böden und Wände in der Ferne",
        "異方性 16x: 遠くの床や壁がくっきりします";
    Suavizado:
        "Suavizado de bordes",
        "Anti-aliasing",
        "Suavização de bordas",
        "Anticrénelage",
        "Kantenglättung",
        "アンチエイリアス";
    SuavizadoAyuda:
        "MSAA 4x: reduce los dientes de sierra. Exige más a la gráfica",
        "MSAA 4x: reduces jagged edges. Needs more from the GPU",
        "MSAA 4x: reduz o serrilhado. Exige mais da placa de vídeo",
        "MSAA 4x : réduit l'effet d'escalier. Sollicite plus la carte graphique",
        "MSAA 4x: verringert Treppenkanten. Fordert die Grafikkarte stärker",
        "MSAA 4x: 輪郭のギザギザを軽減します。GPU負荷が増えます";
    Estatica:
        "Filtro de estática",
        "Static filter",
        "Filtro de estática",
        "Filtre de parasites",
        "Rauschfilter",
        "ノイズフィルター";
    EstaticaAyuda:
        "El grano de la imagen. 100% es el original; 0% lo quita",
        "The picture's grain. 100% is the original; 0% removes it",
        "O granulado da imagem. 100% é o original; 0% o remove",
        "Le grain de l'image. 100 % est l'original ; 0 % le retire",
        "Das Bildrauschen. 100 % ist das Original; 0 % entfernt es",
        "映像のざらつき。100% が元の状態、0% で消えます";
    BarrasNegras:
        "Barras negras en cinemáticas",
        "Black bars in cutscenes",
        "Barras pretas nas cenas",
        "Bandes noires des cinématiques",
        "Schwarze Balken in Zwischensequenzen",
        "ムービーの黒帯";
    BarrasNegrasAyuda:
        "Las de arriba y abajo del original. OFF: la escena llena la pantalla",
        "The original's, above and below. OFF: the scene fills the screen",
        "As de cima e de baixo do original. OFF: a cena preenche a tela",
        "Celles de l'original, en haut et en bas. OFF : la scène remplit l'écran",
        "Die oben und unten im Original. OFF: Die Szene füllt den Bildschirm",
        "オリジナルの上下の黒帯です。OFF にすると画面全体に表示します";
    OcultarRaton:
        "Ocultar cursor (Teclado y ratón)",
        "Hide cursor (Keyboard and mouse)",
        "Ocultar cursor (Teclado e mouse)",
        "Masquer le curseur (Clavier et souris)",
        "Cursor ausblenden (Tastatur und Maus)",
        "カーソルを隠す (キーボードとマウス)";
    OcultarRatonAyuda:
        "Solo el círculo que se ve con Harry; el ojo se queda",
        "Only the circle shown with Harry; the eye stays",
        "Só o círculo que aparece com o Harry; o olho permanece",
        "Seulement le cercle affiché avec Harry ; l'œil reste",
        "Nur der Kreis bei Harry; das Auge bleibt",
        "ハリーの操作中に出る円だけを隠し、目は残します";
    OcultarMando:
        "Ocultar cursor (Mando)",
        "Hide cursor (Controller)",
        "Ocultar cursor (Controle)",
        "Masquer le curseur (Manette)",
        "Cursor ausblenden (Controller)",
        "カーソルを隠す (コントローラー)";
    OcultarMandoAyuda:
        "Lo mismo, al jugar con mando",
        "The same, when playing with a controller",
        "O mesmo, ao jogar com controle",
        "De même, avec une manette",
        "Dasselbe beim Spielen mit Controller",
        "コントローラーで遊ぶときの設定";
    NavVideo:
        "Video",
        "Video",
        "Vídeo",
        "Vidéo",
        "Video",
        "ビデオ";
    VideoAntetitulo:
        "Imagen y arranque",
        "Picture and startup",
        "Imagem e início",
        "Image et démarrage",
        "Bild und Start",
        "映像と起動";
    NavAudio:
        "Audio",
        "Audio",
        "Áudio",
        "Audio",
        "Audio",
        "オーディオ";
    AudioAntetitulo:
        "Sonido y dispositivos",
        "Sound and devices",
        "Som e dispositivos",
        "Son et périphériques",
        "Ton und Geräte",
        "サウンドとデバイス";
    AudioTitulo:
        "Salida de audio y volumen",
        "Audio output and volume",
        "Saída de áudio e volume",
        "Sortie audio et volume",
        "Audioausgabe und Lautstärke",
        "音声出力と音量";
    AudioTexto:
        "Por dónde suena el juego y a qué volumen.",
        "Where the game plays its sound, and how loud.",
        "Por onde sai o som do jogo e em que volume.",
        "Où sort le son du jeu, et à quel volume.",
        "Wo der Ton des Spiels ausgegeben wird und wie laut.",
        "ゲームの音声の出力先と音量です。";
    Salida:
        "Dispositivo de salida de audio",
        "Audio output device",
        "Dispositivo de saída de áudio",
        "Périphérique de sortie audio",
        "Audioausgabegerät",
        "音声出力デバイス";
    SalidaAyuda:
        "Por donde sale el audio general",
        "Where the main audio plays",
        "Por onde sai o áudio geral",
        "Où sort l'audio général",
        "Hier wird der allgemeine Ton ausgegeben",
        "全体の音声を出力するデバイス";
    Volumen:
        "Volumen maestro",
        "Master volume",
        "Volume geral",
        "Volume principal",
        "Gesamtlautstärke",
        "マスター音量";
    VolumenAyuda:
        "El de todo el juego, incluidos los audios del Wiimote",
        "For the whole game, Wiimote audio included",
        "O de todo o jogo, incluindo os áudios do Wiimote",
        "Celui de tout le jeu, sons de la Wiimote compris",
        "Für das ganze Spiel, auch für den Wiimote-Ton",
        "Wiiリモコンの音声を含む、ゲーム全体の音量";
    SalidaMando:
        "Dispositivo de salida de audio Wiimote",
        "Wiimote audio output device",
        "Dispositivo de saída de áudio do Wiimote",
        "Périphérique de sortie audio Wiimote",
        "Wiimote-Audioausgabegerät",
        "Wiiリモコン音声の出力デバイス";
    SalidaMandoAyuda:
        "Lo que en la Wii sonaba por el mando, como las llamadas. El altavoz del DualSense aparece aquí al conectarlo por cable USB",
        "What the Wii played through the remote, such as phone calls. The DualSense speaker is listed here when connected by USB cable",
        "O que no Wii saía pelo controle, como as ligações. O alto-falante do DualSense aparece aqui ao conectá-lo por cabo USB",
        "Ce que la Wii jouait par la télécommande, comme les appels. Le haut-parleur de la DualSense apparaît ici si elle est branchée en USB",
        "Was auf der Wii aus der Fernbedienung kam, etwa Anrufe. Der DualSense-Lautsprecher erscheint hier, wenn er per USB-Kabel verbunden ist",
        "電話の音声など、Wiiでリモコンから鳴っていた音。DualSenseのスピーカーは、USBケーブルで接続するとここに表示されます";
    VolumenMando:
        "Volumen audios Wiimote",
        "Wiimote audio volume",
        "Volume dos áudios do Wiimote",
        "Volume des sons Wiimote",
        "Wiimote-Lautstärke",
        "Wiiリモコン音声の音量";
    VolumenMandoAyuda:
        "Únicamente el de los audios del Wiimote",
        "Only for the Wiimote audio",
        "Somente o dos áudios do Wiimote",
        "Uniquement celui des sons de la Wiimote",
        "Nur für den Wiimote-Ton",
        "Wiiリモコンの音声だけの音量";
    GananciaMando:
        "Ganancia audios Wiimote",
        "Wiimote audio gain",
        "Ganho dos áudios do Wiimote",
        "Gain des sons Wiimote",
        "Wiimote-Verstärkung",
        "Wiiリモコン音声の増幅";
    GananciaMandoAyuda:
        "Súbela si las llamadas se oyen bajas",
        "Raise it if the calls sound too quiet",
        "Aumente se as chamadas soarem baixas",
        "À augmenter si les appels sont trop faibles",
        "Erhöhen, wenn Anrufe zu leise sind",
        "通話が小さいときに上げます";
    SalidaWindows:
        "Predeterminado de Windows (AUTO)",
        "Windows default (AUTO)",
        "Padrão do Windows (AUTO)",
        "Par défaut de Windows (AUTO)",
        "Windows-Standard (AUTO)",
        "Windowsの既定 (AUTO)";
    SalidaFuera:
        "{0} (desconectado)",
        "{0} (disconnected)",
        "{0} (desconectado)",
        "{0} (déconnecté)",
        "{0} (getrennt)",
        "{0} (未接続)";
    IntrosTitulo:
        "Omitir videos de introducción",
        "Skip intro videos",
        "Pular vídeos de introdução",
        "Passer les vidéos d'introduction",
        "Intro-Videos überspringen",
        "イントロ映像のスキップ";
    IntrosTexto:
        "En OFF, la intro se ve como en el juego original. En ON, se omite. Con las tres en ON, va directo al menú principal.",
        "OFF: the intro plays, as in the original game. ON: it is skipped. With all three ON, it goes straight to the main menu.",
        "Em OFF, a intro é exibida como no jogo original. Em ON, é pulada. Com as três em ON, vai direto ao menu principal.",
        "Sur OFF, l'intro est affichée comme dans le jeu original. Sur ON, elle est passée. Avec les trois sur ON, le jeu va directement au menu principal.",
        "OFF: Das Intro wird wie im Original gezeigt. ON: Es wird übersprungen. Sind alle drei auf ON, startet das Spiel direkt im Hauptmenü.",
        "OFF ではオリジナルどおりに表示、ON ではスキップします。3 つとも ON にすると、すぐにメインメニューへ進みます。";
    IntroNintendo:
        "Intros de Nintendo",
        "Nintendo intros",
        "Intros da Nintendo",
        "Intros de Nintendo",
        "Nintendo-Intros",
        "任天堂のイントロ";
    IntroNintendoAyuda:
        "La correa del mando de Wii y el aviso del Nunchuk",
        "The Wii Remote strap and the Nunchuk notice",
        "A correia do Wii Remote e o aviso do Nunchuk",
        "La dragonne de la télécommande Wii et l'avis du Nunchuk",
        "Handschlaufe der Wii-Fernbedienung und Nunchuk-Hinweis",
        "Wii リモコンのストラップとヌンチャクの案内";
    IntroAdvertencia:
        "Intro de advertencia",
        "Warning intro",
        "Intro de aviso",
        "Intro d'avertissement",
        "Warnhinweis-Intro",
        "警告のイントロ";
    IntroAdvertenciaAyuda:
        "El título del juego con los avisos legales y la advertencia psicológica",
        "The game title with the legal notices and the psychology warning",
        "O título do jogo com os avisos legais e o aviso psicológico",
        "Le titre du jeu avec les mentions légales et l'avertissement psychologique",
        "Spieltitel mit rechtlichen Hinweisen und die Psychologie-Warnung",
        "権利表記つきのタイトル画面と心理に関する警告";
    IntroEstudios:
        "Intro de Konami y Climax",
        "Konami and Climax intro",
        "Intro da Konami e Climax",
        "Intro de Konami et Climax",
        "Konami- und Climax-Intro",
        "Konami と Climax のイントロ";
    IntroEstudiosAyuda:
        "Los logotipos de las desarrolladoras",
        "The developers' logos",
        "Os logotipos das desenvolvedoras",
        "Les logos des développeurs",
        "Die Logos der Entwickler",
        "開発会社のロゴ";
    NavControles:
        "Controles",
        "Controls",
        "Controles",
        "Contrôles",
        "Steuerung",
        "操作設定";
    ControlesAntetitulo:
        "Teclado y ratón",
        "Keyboard and mouse",
        "Teclado e mouse",
        "Clavier et souris",
        "Tastatur und Maus",
        "キーボードとマウス";
    ControlesTexto:
        "Haz clic en una tecla y pulsa la nueva; también vale un botón del ratón. Los cambios se aplican al abrir el juego.",
        "Click a key and press the new one; a mouse button works too. Changes apply when the game is opened.",
        "Clique em uma tecla e pressione a nova; um botão do mouse também vale. As mudanças valem ao abrir o jogo.",
        "Cliquez sur une touche et appuyez sur la nouvelle ; un bouton de la souris convient aussi. Les changements s'appliquent au lancement du jeu.",
        "Klicke auf eine Taste und drücke die neue; auch eine Maustaste geht. Änderungen gelten ab dem nächsten Spielstart.",
        "キーをクリックして新しいキーを押してください。マウスのボタンも使えます。変更はゲームの起動時に反映されます。";
    TeclasFabrica:
        "Restablecer teclas",
        "Reset keys",
        "Redefinir teclas",
        "Réinitialiser les touches",
        "Tasten zurücksetzen",
        "キーを初期化";
    PulsaTecla:
        "Pulsa una tecla...",
        "Press a key...",
        "Pressione uma tecla...",
        "Appuyez...",
        "Taste drücken...",
        "キーを押す...";
    TeclaNo:
        "Esa tecla no se puede usar en el juego. Prueba con otra.",
        "That key can't be used in the game. Try another one.",
        "Essa tecla não pode ser usada no jogo. Tente outra.",
        "Cette touche ne peut pas être utilisée dans le jeu. Essayez-en une autre.",
        "Diese Taste kann im Spiel nicht verwendet werden. Versuche eine andere.",
        "そのキーはゲームでは使えません。別のキーをお試しください。";
    TeclaCambiada:
        "Esa tecla ya se usaba: «{0}» pasa a ser {1}.",
        "That key was in use: “{0}” is now {1}.",
        "Essa tecla já estava em uso: “{0}” agora é {1}.",
        "Cette touche était déjà utilisée : « {0} » devient {1}.",
        "Diese Taste war belegt: „{0}“ liegt jetzt auf {1}.",
        "そのキーは使用中でした。「{0}」は {1} になりました。";
    TeclaPausa:
        "Esa tecla ya es la de «{0}». Elige otra para Pausa.",
        "That key is already “{0}”. Choose another one for Pause.",
        "Essa tecla já é a de “{0}”. Escolha outra para Pausa.",
        "Cette touche est déjà celle de « {0} ». Choisissez-en une autre pour Pause.",
        "Diese Taste ist bereits „{0}“. Wähle eine andere für Pause.",
        "そのキーは「{0}」で使用中です。ポーズには別のキーを選んでください。";
    GrupoMoverse:
        "Movimiento",
        "Movement",
        "Movimento",
        "Déplacement",
        "Bewegung",
        "移動";
    GrupoAcciones:
        "Acciones",
        "Actions",
        "Ações",
        "Actions",
        "Aktionen",
        "アクション";
    GrupoTelefono:
        "Teléfono",
        "Cell phone",
        "Telefone",
        "Téléphone",
        "Handy",
        "携帯電話";
    MenusTitulo:
        "Lo que no cambia",
        "What stays the same",
        "O que não muda",
        "Ce qui ne change pas",
        "Was gleich bleibt",
        "変わらない操作";
    MenusTexto:
        "En los menús: flechas para elegir, Intro para confirmar, Esc para volver y Supr para borrar.",
        "In menus: arrows to choose, Enter to confirm, Esc to go back and Delete to erase.",
        "Nos menus: setas para escolher, Enter para confirmar, Esc para voltar e Delete para apagar.",
        "Dans les menus : flèches pour choisir, Entrée pour confirmer, Échap pour revenir et Suppr pour effacer.",
        "In Menüs: Pfeile zum Auswählen, Enter zum Bestätigen, Esc für Zurück und Entf zum Löschen.",
        "メニュー: 矢印で選択、Enter で決定、Esc で戻る、Delete で消去。";
    EscTexto:
        "Durante una escena, la tecla de Pausa abre el menú, y desde ahí puedes omitirla. Los videos se omiten con Esc.",
        "During a cutscene, the Pause key opens the menu, where you can skip it. Videos are skipped with Esc.",
        "Durante uma cena, a tecla de Pausa abre o menu, onde você pode pulá-la. Os vídeos são pulados com Esc.",
        "Pendant une scène, la touche Pause ouvre le menu, d'où vous pouvez la passer. Les vidéos se passent avec Échap.",
        "In einer Szene öffnet die Pausetaste das Menü, in dem du sie überspringen kannst. Videos überspringt Esc.",
        "シーン中はポーズキーでメニューを開き、そこからスキップできます。動画は Esc でスキップします。";
    ClicTexto:
        "El clic izquierdo también acciona. El ratón mira y, al moverlo de un lado a otro, te sacude a los enemigos.",
        "Left click also performs actions. The mouse looks around and, moved from side to side, throws off enemies.",
        "O clique esquerdo também aciona. O mouse olha e, movido de um lado para o outro, afasta os inimigos.",
        "Le clic gauche sert aussi à agir. La souris sert à regarder et, en la bougeant d'un côté à l'autre, à se dégager des ennemis.",
        "Linksklick löst ebenfalls Aktionen aus. Mit der Maus siehst du dich um; hin und her bewegt, schüttelt sie Gegner ab.",
        "左クリックでもアクションできます。マウスで視点を動かし、左右に振ると敵を振りほどきます。";
    ManoTexto:
        "Con la mano en pantalla, mantén el clic izquierdo para coger, y Q o E para girar lo cogido.",
        "With the hand on screen, hold left click to grab, and Q or E to turn what you hold.",
        "Com a mão na tela, segure o clique esquerdo para pegar, e Q ou E para girar o objeto.",
        "Avec la main à l'écran, maintenez le clic gauche pour saisir, et Q ou E pour tourner l'objet.",
        "Mit der Hand im Bild: Linksklick halten zum Greifen, Q oder E dreht den Gegenstand.",
        "手のカーソルでは、左クリック長押しでつかみ、Q か E で回します。";
    MandosTexto:
        "Los mandos siguen con sus controles. Con la mano: joystick izquierdo, A o ✕ para coger, y L1/R1 o LB/RB para girar.",
        "Gamepads keep their controls. With the hand: left stick, A or ✕ to grab, and L1/R1 or LB/RB to turn.",
        "Os controles continuam iguais. Com a mão: analógico esquerdo, A ou ✕ para pegar, e L1/R1 ou LB/RB para girar.",
        "Les manettes gardent leurs commandes. Avec la main : stick gauche, A ou ✕ pour saisir, L1/R1 ou LB/RB pour tourner.",
        "Controller behalten ihre Belegung. Mit der Hand: linker Stick, A oder ✕ zum Greifen, L1/R1 oder LB/RB zum Drehen.",
        "コントローラーの操作は同じです。手のカーソルは左スティック、A か ✕ でつかみ、L1/R1 か LB/RB で回します。";
    FnAdelante:
        "Caminar adelante",
        "Walk forward",
        "Andar para a frente",
        "Avancer",
        "Vorwärts gehen",
        "前進";
    FnAtras:
        "Caminar atrás",
        "Walk backward",
        "Andar para trás",
        "Reculer",
        "Rückwärts gehen",
        "後退";
    FnIzquierda:
        "Caminar a la izquierda",
        "Walk left",
        "Andar para a esquerda",
        "Aller à gauche",
        "Nach links gehen",
        "左へ移動";
    FnDerecha:
        "Caminar a la derecha",
        "Walk right",
        "Andar para a direita",
        "Aller à droite",
        "Nach rechts gehen",
        "右へ移動";
    FnCorrer:
        "Correr",
        "Run",
        "Correr",
        "Courir",
        "Rennen",
        "走る";
    FnLento:
        "Caminar lento (mantener)",
        "Walk slowly (hold)",
        "Andar devagar (segurar)",
        "Marcher lentement (maintenir)",
        "Langsam gehen (halten)",
        "ゆっくり歩く (長押し)";
    FnVoltear:
        "Voltear atrás",
        "Look back",
        "Olhar para trás",
        "Regarder en arrière",
        "Zurückblicken",
        "後ろを見る";
    FnAccionar:
        "Accionar",
        "Action",
        "Ação",
        "Action",
        "Aktion",
        "アクション";
    FnLinterna:
        "Linterna",
        "Flashlight",
        "Lanterna",
        "Torche",
        "Taschenlampe",
        "懐中電灯";
    FnBengala:
        "Bengala",
        "Flare",
        "Sinalizador",
        "Fusée",
        "Leuchtfackel",
        "発炎筒";
    FnZoom:
        "Zoom",
        "Zoom",
        "Zoom",
        "Zoom",
        "Zoom",
        "ズーム";
    FnTelefono:
        "Teléfono",
        "Cell phone",
        "Telefone",
        "Téléphone",
        "Handy",
        "携帯電話";
    FnMarcar:
        "Marcar",
        "Dial",
        "Discar",
        "Composer",
        "Wählen",
        "ダイヤル";
    FnGps:
        "GPS",
        "GPS",
        "GPS",
        "GPS",
        "GPS",
        "GPS";
    FnCamara:
        "Cámara",
        "Camera",
        "Câmera",
        "Appareil photo",
        "Kamera",
        "カメラ";
    FnEstadisticas:
        "Estadísticas de rendimiento",
        "Performance stats",
        "Estatísticas de desempenho",
        "Statistiques de performance",
        "Leistungsanzeige",
        "パフォーマンス表示";
    FnPausa:
        "Pausa",
        "Pause",
        "Pausa",
        "Pause",
        "Pause",
        "ポーズ";
    TeclaEspacio:
        "Espacio",
        "Space",
        "Espaço",
        "Espace",
        "Leertaste",
        "スペース";
    TeclaIntro:
        "Intro",
        "Enter",
        "Enter",
        "Entrée",
        "Enter",
        "Enter";
    TeclaRetroceso:
        "Retroceso",
        "Backspace",
        "Backspace",
        "Retour arrière",
        "Rücktaste",
        "Backspace";
    TeclaSupr:
        "Supr",
        "Delete",
        "Delete",
        "Suppr",
        "Entf",
        "Delete";
    TeclaInsert:
        "Insert",
        "Insert",
        "Insert",
        "Inser",
        "Einfg",
        "Insert";
    TeclaInicio:
        "Inicio",
        "Home",
        "Home",
        "Début",
        "Pos1",
        "Home";
    TeclaFin:
        "Fin",
        "End",
        "End",
        "Fin",
        "Ende",
        "End";
    TeclaRePag:
        "Re Pág",
        "Page Up",
        "Page Up",
        "Pg préc",
        "Bild auf",
        "Page Up";
    TeclaAvPag:
        "Av Pág",
        "Page Down",
        "Page Down",
        "Pg suiv",
        "Bild ab",
        "Page Down";
    TeclaBloq:
        "Bloq Mayús",
        "Caps Lock",
        "Caps Lock",
        "Verr. maj",
        "Feststelltaste",
        "Caps Lock";
    TeclaCtrlIzq:
        "Ctrl izq.",
        "Left Ctrl",
        "Ctrl esq.",
        "Ctrl gauche",
        "Strg links",
        "左 Ctrl";
    TeclaCtrlDer:
        "Ctrl der.",
        "Right Ctrl",
        "Ctrl dir.",
        "Ctrl droit",
        "Strg rechts",
        "右 Ctrl";
    TeclaArriba:
        "Flecha arriba",
        "Up arrow",
        "Seta para cima",
        "Flèche haut",
        "Pfeil hoch",
        "↑";
    TeclaAbajo:
        "Flecha abajo",
        "Down arrow",
        "Seta para baixo",
        "Flèche bas",
        "Pfeil runter",
        "↓";
    TeclaIzq:
        "Flecha izquierda",
        "Left arrow",
        "Seta esquerda",
        "Flèche gauche",
        "Pfeil links",
        "←";
    TeclaDer:
        "Flecha derecha",
        "Right arrow",
        "Seta direita",
        "Flèche droite",
        "Pfeil rechts",
        "→";
    ClicIzq:
        "Clic izquierdo",
        "Left click",
        "Clique esquerdo",
        "Clic gauche",
        "Linksklick",
        "左クリック";
    ClicDer:
        "Clic derecho",
        "Right click",
        "Clique direito",
        "Clic droit",
        "Rechtsklick",
        "右クリック";
    ClicCentro:
        "Clic central",
        "Middle click",
        "Clique central",
        "Clic central",
        "Mittelklick",
        "中クリック";
    BotonRaton:
        "Botón del ratón",
        "Mouse button",
        "Botão do mouse",
        "Bouton souris",
        "Maustaste",
        "マウスボタン";
    ControlApps:
        "El Control inteligente de aplicaciones de Windows está activado y puede bloquear el juego compilado, porque no lleva firma.",
        "Windows Smart App Control is on and may block the compiled game, because it is not signed.",
        "O Controle Inteligente de Aplicativos do Windows está ativado e pode bloquear o jogo compilado, por não ter assinatura.",
        "Le Contrôle intelligent des applications de Windows est activé et peut bloquer le jeu compilé, car il n'est pas signé.",
        "Die intelligente App-Steuerung von Windows ist aktiv und kann das kompilierte Spiel blockieren, da es nicht signiert ist.",
        "Windowsのスマート アプリ コントロールが有効なため、署名のないコンパイル済みゲームがブロックされる場合があります。";
    ActualizarJugar:
        "ACTUALIZAR Y JUGAR",
        "UPDATE & PLAY",
        "ATUALIZAR E JOGAR",
        "METTRE À JOUR ET JOUER",
        "AKTUALISIEREN & SPIELEN",
        "更新してプレイ";
    PildoraNovedad:
        "ACTUALIZACIÓN DISPONIBLE",
        "UPDATE AVAILABLE",
        "ATUALIZAÇÃO DISPONÍVEL",
        "MISE À JOUR DISPONIBLE",
        "UPDATE VERFÜGBAR",
        "更新あり";
    HayNovedad:
        "El launcher trae cambios del juego: se vuelve a construir. Tus partidas no se tocan.",
        "The launcher brings changes to the game: rebuilding it. Your saves are not touched.",
        "O launcher traz mudanças no jogo: ele será recompilado. Seus saves não são alterados.",
        "Le launcher apporte des changements au jeu : il est reconstruit. Vos sauvegardes ne sont pas touchées.",
        "Der Launcher bringt Änderungen am Spiel mit: Es wird neu gebaut. Deine Spielstände bleiben unberührt.",
        "ランチャーにゲームの変更が含まれているため、再ビルドします。セーブデータは変更されません。";
    Tal:
        "{0}",
        "{0}",
        "{0}",
        "{0}",
        "{0}",
        "{0}";
    Prueba:
        "{0} {1}: {2}",
        "{0} {1}: {2}",
        "{0} {1}: {2}",
        "{0} {1}: {2}",
        "{0} {1}: {2}",
        "{0} {1}: {2}";
    ConfTexto:
        "Selecciona tu copia legal de Wii (R5WEA4) y ajusta las opciones principales.",
        "Select your legal Wii copy (R5WEA4) and adjust the main options.",
        "Selecione sua cópia legal de Wii (R5WEA4) e ajuste as opções principais.",
        "Sélectionnez votre copie légale Wii (R5WEA4) et ajustez les options principales.",
        "Wähle deine legale Wii-Kopie (R5WEA4) und passe die Grundeinstellungen an.",
        "お持ちの Wii 正規ソフト (R5WEA4) を選択し、基本設定を行ってください。";
    CopiaTexto:
        "Este launcher no incluye archivos del juego. Selecciona o arrastra aquí tu copia de R5WEA4 (edición Wii USA) en formato WBFS.",
        "This launcher does not include game files. Select or drop your copy of R5WEA4 (Wii USA) in WBFS format.",
        "Este launcher não inclui arquivos do jogo. Selecione ou arraste sua cópia de R5WEA4 (Wii USA) em formato WBFS.",
        "Ce lanceur n'inclut aucun fichier du jeu. Sélectionnez ou déposez votre copie de R5WEA4 (Wii USA) au format WBFS.",
        "Dieser Launcher enthält keine Spieldateien. Wähle deine Kopie von R5WEA4 (Wii USA) im WBFS-Format oder lege sie hier ab.",
        "本ランチャーにはゲームファイルは含まれません。お持ちの R5WEA4 (Wii 北米版) の WBFS ファイルを選択またはドロップしてください。";
    CopiaArrastra:
        "Arrastra aquí tu archivo .wbfs...",
        "Drop your .wbfs file here...",
        "Arraste aqui seu arquivo .wbfs...",
        "Déposez ici votre fichier .wbfs...",
        ".wbfs-Datei hier ablegen...",
        ".wbfs ファイルをここにドロップ...";
    BotonImagen:
        "Seleccionar imagen (.wbfs)",
        "Select image (.wbfs)",
        "Selecionar imagem (.wbfs)",
        "Choisir une image (.wbfs)",
        "Abbild auswählen (.wbfs)",
        "イメージを選択 (.wbfs)";
    CambiarImagen:
        "Cambiar imagen",
        "Change image",
        "Trocar imagem",
        "Changer l'image",
        "Abbild ändern",
        "イメージを変更";
    RapidoTexto:
        "Se guardan en la configuración del juego al pulsar Guardar o Jugar.",
        "Stored in the game's configuration when you press Save or Play.",
        "São gravados na configuração do jogo ao pressionar Salvar ou Jogar.",
        "Enregistrés dans la configuration du jeu avec Enregistrer ou Jouer.",
        "Werden mit Speichern oder Spielen in die Spielkonfiguration übernommen.",
        "「保存」または「プレイ」でゲームの設定に書き込まれます。";
    PantallaAyuda:
        "Ventana o pantalla completa",
        "Windowed or fullscreen",
        "Janela ou tela cheia",
        "Fenêtré ou plein écran",
        "Fenster oder Vollbild",
        "ウィンドウまたはフルスクリーン";
    VsyncAyuda:
        "Evita cortes en la imagen",
        "Prevents screen tearing",
        "Evita cortes na imagem",
        "Évite le déchirement de l'image",
        "Verhindert Bildrisse",
        "画面のティアリングを防ぎます";
    EtExtraer:
        "Extracción del disco",
        "Disc Extraction",
        "Extração do disco",
        "Extraction du disque",
        "Disc-Extraktion",
        "ディスク展開";
    ConsTexto:
        "Verifica tu copia legal, extrae el disco, traduce el juego con DolRecomp y lo compila para tu PC.",
        "Verifies your legal copy, extracts the disc, translates the game with DolRecomp and compiles it for your PC.",
        "Verifica sua cópia legal, extrai o disco, traduz o jogo com DolRecomp e o compila para o seu PC.",
        "Vérifie votre copie légale, extrait le disque, traduit le jeu avec DolRecomp et le compile pour votre PC.",
        "Prüft deine legale Kopie, entpackt die Disc, übersetzt das Spiel mit DolRecomp und kompiliert es für deinen PC.",
        "正規コピーを検証し、ディスクを展開し、DolRecomp で変換して PC 用にコンパイルします。";
    AbrirCarpeta:
        "Carpeta del juego",
        "Game folder",
        "Pasta do jogo",
        "Dossier du jeu",
        "Spielordner",
        "ゲームフォルダ";
    AbrirPartidas:
        "Carpeta de guardado",
        "Save folder",
        "Pasta de saves",
        "Dossier de sauvegarde",
        "Speicherordner",
        "セーブフォルダ";
    AbrirRegistro:
        "Abrir game.log",
        "Open game.log",
        "Abrir game.log",
        "Ouvrir game.log",
        "game.log öffnen",
        "game.log を開く";
    VerId:
        "Identificador del disco",
        "Disc ID",
        "Identificador do disco",
        "Identifiant du disque",
        "Disc-Kennung",
        "ディスク ID";
    VerIdOk:
        "{0} · revisión {1}",
        "{0} · revision {1}",
        "{0} · revisão {1}",
        "{0} · révision {1}",
        "{0} · Revision {1}",
        "{0} · リビジョン {1}";
    VerTitulo:
        "Título del disco",
        "Disc title",
        "Título do disco",
        "Titre du disque",
        "Disc-Titel",
        "ディスクタイトル";
    VerCompleto:
        "Presente y completo",
        "Present and complete",
        "Presente e completo",
        "Présent et complet",
        "Vorhanden und vollständig",
        "存在・完全";
    VerVideos:
        "{0} vídeos del disco completos",
        "{0} disc videos complete",
        "{0} vídeos do disco completos",
        "{0} vidéos du disque complètes",
        "{0} Disc-Videos vollständig",
        "ディスクの動画 {0} 本";
    VerCodigoOk:
        "SHA-256 correcto",
        "SHA-256 matches",
        "SHA-256 correto",
        "SHA-256 correct",
        "SHA-256 stimmt",
        "SHA-256 一致";
    VerCodigoMal:
        "SHA-256 distinto del original",
        "SHA-256 differs from the original",
        "SHA-256 diferente do original",
        "SHA-256 différent de l'original",
        "SHA-256 weicht vom Original ab",
        "SHA-256 が一致しません";
    VerArchivosN:
        "{0} de {1} correctos",
        "{0} of {1} correct",
        "{0} de {1} corretos",
        "{0} sur {1} corrects",
        "{0} von {1} korrekt",
        "{1} 個中 {0} 個が正常";
    ResumenBien:
        "Copia correcta de Silent Hill: Shattered Memories.",
        "Valid copy of Silent Hill: Shattered Memories.",
        "Cópia correta de Silent Hill: Shattered Memories.",
        "Copie valide de Silent Hill: Shattered Memories.",
        "Gültige Kopie von Silent Hill: Shattered Memories.",
        "Silent Hill: Shattered Memories の正しいコピーです。";
    Verificando:
        "Verificando la copia...",
        "Verifying the copy...",
        "Verificando a cópia...",
        "Vérification de la copie...",
        "Kopie wird geprüft...",
        "コピーを検証中...";
    OtroJuego:
        "Es otro juego u otra región ({0}). Se requiere R5WEA4 (Wii USA).",
        "Different game or region ({0}). R5WEA4 (Wii USA) is required.",
        "Outro jogo ou região ({0}). É necessário R5WEA4 (Wii USA).",
        "Autre jeu ou région ({0}). R5WEA4 (Wii USA) est requis.",
        "Anderes Spiel oder andere Region ({0}). R5WEA4 (Wii USA) erforderlich.",
        "別のゲームまたは地域です ({0})。R5WEA4 (Wii 北米版) が必要です。";
    CopiaModificada:
        "La copia está incompleta o modificada: {0}.",
        "The copy is incomplete or modified: {0}.",
        "A cópia está incompleta ou modificada: {0}.",
        "La copie est incomplète ou modifiée : {0}.",
        "Die Kopie ist unvollständig oder verändert: {0}.",
        "コピーが不完全か改変されています: {0}";
    NoLegible:
        "No es una imagen de disco de Wii que se pueda leer.",
        "Not a readable Wii disc image.",
        "Não é uma imagem de disco de Wii legível.",
        "Ce n'est pas une image disque Wii lisible.",
        "Kein lesbares Wii-Disc-Abbild.",
        "読み取り可能な Wii ディスクイメージではありません。";
    SoloWbfs:
        "Solo se admiten copias en formato WBFS (.wbfs).",
        "Only copies in WBFS format (.wbfs) are supported.",
        "Só são aceitas cópias em formato WBFS (.wbfs).",
        "Seules les copies au format WBFS (.wbfs) sont prises en charge.",
        "Nur Kopien im WBFS-Format (.wbfs) werden unterstützt.",
        "WBFS 形式 (.wbfs) のコピーのみ対応しています。";
    CarpetaMala:
        "En esa carpeta no está el juego extraído (falta {0}).",
        "That folder does not contain the extracted game (missing {0}).",
        "Essa pasta não contém o jogo extraído (falta {0}).",
        "Ce dossier ne contient pas le jeu extrait ({0} manquant).",
        "Der Ordner enthält nicht das entpackte Spiel ({0} fehlt).",
        "展開済みのゲームが見つかりません ({0} がありません)。";
    NoExiste:
        "Ya no existe: {0}",
        "No longer exists: {0}",
        "Não existe mais: {0}",
        "N'existe plus : {0}",
        "Existiert nicht mehr: {0}",
        "存在しません: {0}";
    Extrayendo:
        "Extrayendo {0}",
        "Extracting {0}",
        "Extraindo {0}",
        "Extraction de {0}",
        "Entpacke {0}",
        "{0} を展開中";
    Comprobando:
        "Comprobando {0}",
        "Checking {0}",
        "Verificando {0}",
        "Vérification de {0}",
        "Prüfe {0}",
        "{0} を確認中";
    YaExtraido:
        "Los archivos del juego ya estaban extraídos y son correctos.",
        "The game files were already extracted and are correct.",
        "Os arquivos do jogo já estavam extraídos e estão corretos.",
        "Les fichiers du jeu étaient déjà extraits et sont corrects.",
        "Die Spieldateien waren bereits entpackt und sind korrekt.",
        "ゲームファイルは展開済みで、問題ありません。";
    ExtraccionBien:
        "Disco extraído: los {0} archivos coinciden con los originales.",
        "Disc extracted: all {0} files match the originals.",
        "Disco extraído: os {0} arquivos coincidem com os originais.",
        "Disque extrait : les {0} fichiers correspondent aux originaux.",
        "Disc entpackt: alle {0} Dateien stimmen mit den Originalen überein.",
        "ディスクを展開しました。{0} 個のファイルがすべて一致しました。";
    Traduciendo:
        "Traduciendo el código del juego con DolRecomp...",
        "Translating the game code with DolRecomp...",
        "Traduzindo o código do jogo com DolRecomp...",
        "Traduction du code du jeu avec DolRecomp...",
        "Spielcode wird mit DolRecomp übersetzt...",
        "DolRecomp でゲームコードを変換中...";
    TraduccionBien:
        "Código traducido: {0} archivos, {1} ajustes aplicados.",
        "Code translated: {0} files, {1} adjustments applied.",
        "Código traduzido: {0} arquivos, {1} ajustes aplicados.",
        "Code traduit : {0} fichiers, {1} ajustements appliqués.",
        "Code übersetzt: {0} Dateien, {1} Anpassungen angewendet.",
        "コードを変換しました: {0} ファイル、{1} 件の調整を適用。";
    YaTraducido:
        "El código ya estaba traducido.",
        "The code was already translated.",
        "O código já estava traduzido.",
        "Le code était déjà traduit.",
        "Der Code war bereits übersetzt.",
        "コードは変換済みです。";
    Descargando:
        "Descargando el compilador portátil...",
        "Downloading the portable compiler...",
        "Baixando o compilador portátil...",
        "Téléchargement du compilateur portable...",
        "Portabler Compiler wird geladen...",
        "ポータブルコンパイラをダウンロード中...";
    Descomprimiendo:
        "Descomprimiendo el compilador...",
        "Unpacking the compiler...",
        "Descompactando o compilador...",
        "Décompression du compilateur...",
        "Compiler wird entpackt...",
        "コンパイラを展開中...";
    CompiladorBien:
        "Compilador listo (LLVM {0}), con la firma comprobada.",
        "Compiler ready (LLVM {0}), signature checked.",
        "Compilador pronto (LLVM {0}), com assinatura verificada.",
        "Compilateur prêt (LLVM {0}), signature vérifiée.",
        "Compiler bereit (LLVM {0}), Signatur geprüft.",
        "コンパイラの準備完了 (LLVM {0})、署名確認済み。";
    Recursos:
        "Se usan {0} procesos a la vez ({1} GB de memoria libre).",
        "Using {0} processes at once ({1} GB of free memory).",
        "Usando {0} processos ao mesmo tempo ({1} GB de memória livre).",
        "{0} processus en parallèle ({1} Go de mémoire libre).",
        "{0} Prozesse gleichzeitig ({1} GB freier Speicher).",
        "{0} 個のプロセスを同時に使用します (空きメモリ {1} GB)。";
    Compilando:
        "Compilando el juego para tu PC...",
        "Compiling the game for your PC...",
        "Compilando o jogo para o seu PC...",
        "Compilation du jeu pour votre PC...",
        "Spiel wird für deinen PC kompiliert...",
        "PC 用にコンパイル中...";
    Enlazando:
        "Optimizando y enlazando el juego...",
        "Optimizing and linking the game...",
        "Otimizando e vinculando o jogo...",
        "Optimisation et édition de liens...",
        "Spiel wird optimiert und gebunden...",
        "最適化とリンク中...";
    Instalando:
        "Instalando los controles, los iconos y los ajustes...",
        "Installing controls, icons and settings...",
        "Instalando controles, ícones e ajustes...",
        "Installation des contrôles, icônes et réglages...",
        "Steuerung, Symbole und Einstellungen werden installiert...",
        "操作設定・アイコン・設定をインストール中...";
    YaConstruido:
        "El juego ya estaba compilado para este PC.",
        "The game was already compiled for this PC.",
        "O jogo já estava compilado para este PC.",
        "Le jeu était déjà compilé pour ce PC.",
        "Das Spiel war bereits für diesen PC kompiliert.",
        "この PC 用にコンパイル済みです。";
    TodoListo:
        "Todo listo. Ya puedes jugar.",
        "All done. You can play now.",
        "Tudo pronto. Já pode jogar.",
        "Tout est prêt. Vous pouvez jouer.",
        "Alles fertig. Du kannst jetzt spielen.",
        "準備が完了しました。プレイできます。";
    Tardanza:
        "Terminado en {0} min {1} s.",
        "Finished in {0} min {1} s.",
        "Concluído em {0} min {1} s.",
        "Terminé en {0} min {1} s.",
        "Fertig nach {0} min {1} s.",
        "{0} 分 {1} 秒で完了しました。";
    Cancelado:
        "Proceso cancelado.",
        "Process cancelled.",
        "Processo cancelado.",
        "Processus annulé.",
        "Vorgang abgebrochen.",
        "処理をキャンセルしました。";
    SinEspacio:
        "Falta espacio: hacen falta {0} GB libres en el disco del launcher.",
        "Not enough space: {0} GB free are needed on the launcher's drive.",
        "Falta espaço: são necessários {0} GB livres no disco do launcher.",
        "Espace insuffisant : {0} Go libres requis sur le disque du lanceur.",
        "Zu wenig Platz: {0} GB frei auf dem Laufwerk des Launchers nötig.",
        "空き容量が不足しています: ランチャーのドライブに {0} GB 必要です。";
    SinDescarga:
        "No se pudo descargar el compilador. Revisa Internet y la fecha del PC; al repetir, sigue donde iba.",
        "Could not download the compiler. Check your Internet and the PC date; retrying resumes it.",
        "Não foi possível baixar o compilador. Verifique a Internet e a data do PC; ao repetir, continua de onde parou.",
        "Téléchargement du compilateur impossible. Vérifiez Internet et la date du PC ; il reprendra où il en était.",
        "Compiler konnte nicht geladen werden. Prüfe Internet und PC-Datum; ein neuer Versuch setzt fort.",
        "コンパイラをダウンロードできませんでした。接続とPCの日付を確認してください。再試行すると続きから再開します。";
    DescargaMala:
        "La descarga del compilador no coincide con la original y se ha descartado.",
        "The compiler download does not match the original and was discarded.",
        "O download do compilador não coincide com o original e foi descartado.",
        "Le téléchargement du compilateur ne correspond pas à l'original et a été rejeté.",
        "Der Compiler-Download stimmt nicht mit dem Original überein und wurde verworfen.",
        "ダウンロードしたコンパイラが一致しないため破棄しました。";
    FaltaHerramienta:
        "Falta un archivo del launcher: {0}. Extrae el ZIP completo en una carpeta.",
        "A launcher file is missing: {0}. Extract the whole ZIP to a folder.",
        "Falta um arquivo do launcher: {0}. Extraia o ZIP completo em uma pasta.",
        "Fichier du lanceur manquant : {0}. Extrayez tout le ZIP dans un dossier.",
        "Launcher-Datei fehlt: {0}. Entpacke das ganze ZIP in einen Ordner.",
        "ランチャーのファイルがありません: {0}。ZIP全体をフォルダーに展開してください。";
    OrdenMala:
        "{0} ha fallado (código {1}).",
        "{0} failed (code {1}).",
        "{0} falhou (código {1}).",
        "{0} a échoué (code {1}).",
        "{0} ist fehlgeschlagen (Code {1}).",
        "{0} が失敗しました (コード {1})。";
    NoEscribe:
        "No se pudo escribir {0} ({1}).",
        "Could not write {0} ({1}).",
        "Não foi possível gravar {0} ({1}).",
        "Impossible d'écrire {0} ({1}).",
        "{0} konnte nicht geschrieben werden ({1}).",
        "{0} に書き込めませんでした ({1})。";
    NoLee:
        "No se pudo leer {0} ({1}).",
        "Could not read {0} ({1}).",
        "Não foi possível ler {0} ({1}).",
        "Impossible de lire {0} ({1}).",
        "{0} konnte nicht gelesen werden ({1}).",
        "{0} を読み込めませんでした ({1})。";
    CodigoRaro:
        "El código generado no es el esperado: {0}.",
        "The generated code is not as expected: {0}.",
        "O código gerado não é o esperado: {0}.",
        "Le code généré n'est pas celui attendu : {0}.",
        "Der erzeugte Code entspricht nicht der Erwartung: {0}.",
        "生成されたコードが想定と異なります: {0}";
    NoArranca:
        "No se pudo iniciar el juego ({0}).",
        "Could not start the game ({0}).",
        "Não foi possível iniciar o jogo ({0}).",
        "Impossible de lancer le jeu ({0}).",
        "Das Spiel konnte nicht gestartet werden ({0}).",
        "ゲームを起動できませんでした ({0})。";
    CierreMalo:
        "El juego se cerró con un error ({0}). Mira game.log en Avanzado.",
        "The game closed with an error ({0}). See game.log in Advanced.",
        "O jogo fechou com um erro ({0}). Veja game.log em Avançado.",
        "Le jeu s'est fermé avec une erreur ({0}). Voir game.log dans Avancé.",
        "Das Spiel wurde mit einem Fehler beendet ({0}). Siehe game.log unter Erweitert.",
        "ゲームがエラーで終了しました ({0})。詳細設定の game.log を確認してください。";
    Guardados:
        "Ajustes guardados.",
        "Settings saved.",
        "Ajustes salvos.",
        "Réglages enregistrés.",
        "Einstellungen gespeichert.",
        "設定を保存しました。";
    Restablecidos:
        "Ajustes restablecidos.",
        "Settings reset.",
        "Ajustes redefinidos.",
        "Réglages réinitialisés.",
        "Einstellungen zurückgesetzt.",
        "設定を初期化しました。";
    AtajoBien:
        "Acceso directo creado en el Escritorio.",
        "Desktop shortcut created.",
        "Atalho criado na Área de Trabalho.",
        "Raccourci créé sur le Bureau.",
        "Desktop-Verknüpfung erstellt.",
        "デスクトップにショートカットを作成しました。";
    AtajoMal:
        "No se pudo crear el acceso directo.",
        "Could not create the shortcut.",
        "Não foi possível criar o atalho.",
        "Impossible de créer le raccourci.",
        "Verknüpfung konnte nicht erstellt werden.",
        "ショートカットを作成できませんでした。";
    AunNo:
        "El archivo aún no existe.",
        "The file does not exist yet.",
        "O arquivo ainda não existe.",
        "Le fichier n'existe pas encore.",
        "Die Datei existiert noch nicht.",
        "ファイルはまだ存在しません。";
    FiltroImagen:
        "Imagen de Wii (WBFS)",
        "Wii image (WBFS)",
        "Imagem de Wii (WBFS)",
        "Image Wii (WBFS)",
        "Wii-Abbild (WBFS)",
        "Wii イメージ (WBFS)";
    ActBuscar:
        "Buscar actualizaciones",
        "Check for updates",
        "Buscar atualizações",
        "Rechercher des mises à jour",
        "Nach Updates suchen",
        "更新を確認";
    ActBuscando:
        "Buscando...",
        "Checking...",
        "Buscando...",
        "Recherche...",
        "Suche läuft...",
        "確認中...";
    ActHay:
        "Actualizar a la {0}",
        "Update to {0}",
        "Atualizar para a {0}",
        "Passer à la {0}",
        "Auf {0} aktualisieren",
        "{0} に更新";
    ActTitulo:
        "Hay una actualización disponible",
        "An update is available",
        "Há uma atualização disponível",
        "Une mise à jour est disponible",
        "Ein Update ist verfügbar",
        "更新があります";
    ActSub:
        "Tienes la versión {0}. La nueva es la {1} ({2} MB).",
        "You have version {0}. The new one is {1} ({2} MB).",
        "Você tem a versão {0}. A nova é a {1} ({2} MB).",
        "Vous avez la version {0}. La nouvelle est la {1} ({2} Mo).",
        "Du hast Version {0}. Die neue ist {1} ({2} MB).",
        "現在のバージョンは {0}、新しいバージョンは {1} です ({2} MB)。";
    ActNovedades:
        "Novedades de la {0}",
        "What's new in {0}",
        "Novidades da {0}",
        "Nouveautés de la {0}",
        "Neu in {0}",
        "{0} の変更点";
    ActSinNotas:
        "Mejoras y correcciones.",
        "Improvements and fixes.",
        "Melhorias e correções.",
        "Améliorations et corrections.",
        "Verbesserungen und Korrekturen.",
        "改善と修正。";
    ActConserva:
        "Tus partidas, tus ajustes y el juego se conservan. El launcher se cierra y se vuelve a abrir solo.",
        "Your saves, settings and game are kept. The launcher closes and opens again by itself.",
        "Seus saves, ajustes e o jogo são mantidos. O launcher fecha e abre de novo sozinho.",
        "Vos sauvegardes, vos réglages et le jeu sont conservés. Le lanceur se ferme et se rouvre tout seul.",
        "Spielstände, Einstellungen und Spiel bleiben erhalten. Der Launcher schließt sich und öffnet sich von selbst wieder.",
        "セーブ、設定、ゲームはそのまま残ります。ランチャーは自動的に閉じて開き直します。";
    ActLuego:
        "Más tarde",
        "Later",
        "Mais tarde",
        "Plus tard",
        "Später",
        "後で";
    ActAhora:
        "Actualizar ahora",
        "Update now",
        "Atualizar agora",
        "Mettre à jour",
        "Jetzt aktualisieren",
        "今すぐ更新";
    ActBajando:
        "Descargando la actualización...",
        "Downloading the update...",
        "Baixando a atualização...",
        "Téléchargement de la mise à jour...",
        "Update wird heruntergeladen...",
        "更新をダウンロード中...";
    ActInstalando:
        "Instalando la actualización...",
        "Installing the update...",
        "Instalando a atualização...",
        "Installation de la mise à jour...",
        "Update wird installiert...",
        "更新をインストール中...";
    ActUltima:
        "Ya tienes la última versión ({0}).",
        "You already have the latest version ({0}).",
        "Você já tem a versão mais recente ({0}).",
        "Vous avez déjà la dernière version ({0}).",
        "Du hast bereits die neueste Version ({0}).",
        "最新バージョンです ({0})。";
    ActHecha:
        "Launcher actualizado a la versión {0}.",
        "Launcher updated to version {0}.",
        "Launcher atualizado para a versão {0}.",
        "Lanceur mis à jour vers la version {0}.",
        "Launcher auf Version {0} aktualisiert.",
        "ランチャーをバージョン {0} に更新しました。";
    ActSinRed:
        "No se pudo conectar con GitHub. Revisa tu conexión a Internet y vuelve a intentarlo.",
        "Could not reach GitHub. Check your Internet connection and try again.",
        "Não foi possível conectar ao GitHub. Verifique sua conexão com a Internet e tente de novo.",
        "Impossible de joindre GitHub. Vérifiez votre connexion Internet et réessayez.",
        "GitHub ist nicht erreichbar. Prüfe deine Internetverbindung und versuche es erneut.",
        "GitHub に接続できませんでした。インターネット接続を確認して、もう一度お試しください。";
    ActMala:
        "La descarga no llegó bien y se ha descartado. Vuelve a intentarlo.",
        "The download arrived damaged and was discarded. Try again.",
        "O download chegou com erro e foi descartado. Tente de novo.",
        "Le téléchargement est endommagé et a été rejeté. Réessayez.",
        "Der Download war beschädigt und wurde verworfen. Versuche es erneut.",
        "ダウンロードが破損していたため破棄しました。もう一度お試しください。";
    ActNoPuesta:
        "No se pudo instalar la actualización ({0}). Todo sigue como estaba: cierra el juego y vuelve a intentarlo.",
        "Could not install the update ({0}). Nothing has changed: close the game and try again.",
        "Não foi possível instalar a atualização ({0}). Nada mudou: feche o jogo e tente de novo.",
        "Impossible d'installer la mise à jour ({0}). Rien n'a changé : fermez le jeu et réessayez.",
        "Update konnte nicht installiert werden ({0}). Nichts wurde geändert: Schließe das Spiel und versuche es erneut.",
        "更新をインストールできませんでした ({0})。変更はありません。ゲームを閉じて、もう一度お試しください。";
}

/// Texto suelto, sin datos.
pub fn t(idioma: usize, clave: T) -> &'static str { TABLA[clave as usize][idioma] }

/// Texto con sus datos, para poder traducirlo cuando se muestra y no cuando se crea.
#[derive(Clone, Debug, PartialEq)]
pub struct Frase(pub T, pub Vec<String>);

impl Frase {
    pub fn texto(&self, idioma: usize) -> String {
        let mut s = t(idioma, self.0).to_string();
        for (i, dato) in self.1.iter().enumerate() {
            s = s.replace(&format!("{{{i}}}"), dato);
        }
        s
    }
}

/// `frase!(Clave)` o `frase!(Clave, dato, dato...)`
#[macro_export]
macro_rules! frase {
    ($clave:ident $(, $dato:expr)*) => { $crate::textos::Frase($crate::textos::T::$clave, vec![$($dato.to_string()),*]) };
}
