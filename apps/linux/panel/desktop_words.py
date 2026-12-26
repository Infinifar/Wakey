"""Strings specific to desktop service settings. Other labels come from Android."""
FIELDS = "startup login auto_agent auto_bridge auto_live simulate start stop copy agent_hint startup_hint confirm_live saved copied".split()

TEXT = {
    "en": ("Startup", "Open Wakey at sign-in", "Start Wakey Agent", "Start wake bridge",
           "Allow real actions on startup", "Simulation", "Start", "Stop", "Copy key",
           "Choose what a paired phone can do to this computer.",
           "Save each service first. Changes apply next launch. Closing Wakey stops the agent.",
           "Allow paired devices to perform these actions? Unsaved work may be lost.", "Saved", "Key copied for 60 seconds"),
    "zh": ("启动设置", "登录时打开 Wakey", "启动本机控制", "启动唤醒桥接", "自启时允许真实操作",
           "模拟模式", "启动", "停止", "复制密钥", "选择配对手机可以对本机执行的操作。",
           "先保存对应配置。服务开关下次打开 Wakey 时生效，关闭窗口会停止本机控制。",
           "允许配对设备执行以下操作？关机或重启可能导致未保存的数据丢失。", "已保存", "密钥已复制，60 秒后清空"),
    "b+zh+Hant": ("啟動設定", "登入時開啟 Wakey", "啟動本機控制", "啟動喚醒橋接", "自動啟動時允許實際操作",
           "模擬模式", "啟動", "停止", "複製金鑰", "選擇已配對的手機可對這部電腦執行的操作。",
           "請先儲存設定。下次開啟 Wakey 時生效，關閉視窗會停止本機控制。",
           "允許已配對的裝置執行以下操作？未儲存的資料可能會遺失。", "已儲存", "金鑰已複製，60 秒後清除"),
    "ja": ("起動設定", "ログイン時に Wakey を開く", "エージェントを起動", "ブリッジを起動", "起動時に実際の操作を許可",
           "シミュレーション", "開始", "停止", "鍵をコピー", "ペアリング済みのスマホに許可する操作を選択します。",
           "先に設定を保存してください。次回起動時に適用されます。ウィンドウを閉じるとエージェントは停止します。",
           "ペアリング済み端末に操作を許可しますか？未保存の作業が失われる場合があります。", "保存しました", "鍵をコピーしました（60 秒）"),
    "ko": ("시작 설정", "로그인 시 Wakey 열기", "에이전트 시작", "브리지 시작", "시작 시 실제 작업 허용",
           "시뮬레이션", "시작", "중지", "키 복사", "페어링한 휴대폰에서 이 컴퓨터에 실행할 작업을 선택하세요.",
           "먼저 설정을 저장하세요. 다음 실행 시 적용되며 창을 닫으면 에이전트가 중지됩니다.",
           "페어링된 기기에 작업을 허용할까요? 저장하지 않은 내용은 손실될 수 있습니다.", "저장됨", "키를 60초 동안 복사했습니다"),
    "de": ("Autostart", "Wakey bei Anmeldung öffnen", "Agent starten", "Bridge starten", "Beim Start echte Aktionen erlauben",
           "Simulation", "Starten", "Stoppen", "Schlüssel kopieren", "Welche Aktionen darf ein gekoppeltes Telefon auf diesem PC ausführen?",
           "Zuerst speichern. Änderungen gelten beim nächsten Start. Schließen beendet den Agenten.",
           "Aktionen für gekoppelte Geräte erlauben? Ungespeicherte Daten können verloren gehen.", "Gespeichert", "Schlüssel für 60 Sekunden kopiert"),
    "fr": ("Démarrage", "Ouvrir Wakey à la connexion", "Démarrer l’agent", "Démarrer le relais", "Autoriser les actions au démarrage",
           "Simulation", "Démarrer", "Arrêter", "Copier la clé", "Choisissez les actions que le téléphone associé peut effectuer sur cet ordinateur.",
           "Enregistrez d’abord. Les réglages s’appliquent au prochain démarrage. Fermer Wakey arrête l’agent.",
           "Autoriser ces actions sur les appareils associés ? Le travail non enregistré peut être perdu.", "Enregistré", "Clé copiée pour 60 secondes"),
    "es": ("Inicio", "Abrir Wakey al iniciar sesión", "Iniciar el agente", "Iniciar el puente", "Permitir acciones reales al inicio",
           "Simulación", "Iniciar", "Detener", "Copiar clave", "Elige qué puede hacer el teléfono vinculado en este equipo.",
           "Guarda primero. Los cambios se aplican al volver a abrir Wakey. Cerrar la ventana detiene el agente.",
           "¿Permitir estas acciones a dispositivos vinculados? Se puede perder trabajo sin guardar.", "Guardado", "Clave copiada durante 60 segundos"),
    "it": ("Avvio", "Apri Wakey all’accesso", "Avvia agente", "Avvia bridge", "Consenti azioni reali all’avvio",
           "Simulazione", "Avvia", "Ferma", "Copia chiave", "Scegli le operazioni che il telefono associato può eseguire su questo PC.",
           "Salva prima le impostazioni. Le modifiche si applicano al prossimo avvio. Chiudere Wakey arresta l’agente.",
           "Consentire queste azioni ai dispositivi associati? I dati non salvati potrebbero andare persi.", "Salvato", "Chiave copiata per 60 secondi"),
    "pt": ("Inicialização", "Abrir Wakey ao entrar", "Iniciar agente", "Iniciar ponte", "Permitir ações reais ao iniciar",
           "Simulação", "Iniciar", "Parar", "Copiar chave", "Escolha as ações que o celular vinculado pode executar neste computador.",
           "Salve primeiro. As mudanças valem na próxima inicialização. Fechar o Wakey encerra o agente.",
           "Permitir estas ações aos dispositivos vinculados? O trabalho não salvo pode ser perdido.", "Salvo", "Chave copiada por 60 segundos"),
    "ru": ("Автозапуск", "Открывать Wakey при входе", "Запускать агент", "Запускать мост", "Разрешить действия при запуске",
           "Имитация", "Запустить", "Остановить", "Копировать ключ", "Выберите действия, доступные связанному телефону на этом компьютере.",
           "Сначала сохраните настройки. Они вступят в силу при следующем запуске. Закрытие окна остановит агент.",
           "Разрешить действия связанным устройствам? Несохранённые данные могут быть потеряны.", "Сохранено", "Ключ скопирован на 60 секунд"),
    "ar": ("بدء التشغيل", "فتح Wakey عند تسجيل الدخول", "بدء تشغيل الوكيل", "بدء تشغيل الجسر", "السماح بإجراءات فعلية عند التشغيل",
           "محاكاة", "بدء", "إيقاف", "نسخ المفتاح", "اختر الإجراءات التي يمكن للهاتف المقترن تنفيذها على هذا الحاسوب.",
           "احفظ الإعدادات أولاً. تسري التغييرات عند التشغيل التالي. يؤدي إغلاق النافذة إلى إيقاف الوكيل.",
           "هل تسمح للأجهزة المقترنة بهذه الإجراءات؟ قد تفقد العمل غير المحفوظ.", "تم الحفظ", "تم نسخ المفتاح لمدة 60 ثانية"),
    "hi": ("स्टार्टअप", "लॉगिन पर Wakey खोलें", "एजेंट शुरू करें", "ब्रिज शुरू करें", "स्टार्टअप पर असली कार्रवाइयाँ करने दें",
           "सिमुलेशन", "शुरू करें", "रोकें", "कुंजी कॉपी करें", "चुनें कि जुड़ा हुआ फ़ोन इस कंप्यूटर पर क्या कर सकता है।",
           "पहले सेटिंग सहेजें। अगली बार खोलने पर बदलाव लागू होंगे। विंडो बंद करने पर एजेंट रुक जाएगा।",
           "जुड़े उपकरणों को ये कार्रवाइयाँ करने दें? बिना सहेजा काम खो सकता है।", "सहेजा गया", "कुंजी 60 सेकंड के लिए कॉपी की गई"),
}


STATUS = {
    "en": ("Stopped", "Running"), "zh": ("已停止", "运行中"), "b+zh+Hant": ("已停止", "執行中"),
    "ja": ("停止中", "実行中"), "ko": ("중지됨", "실행 중"), "de": ("Gestoppt", "Aktiv"),
    "fr": ("Arrêté", "Actif"), "es": ("Detenido", "Activo"), "it": ("Fermo", "Attivo"),
    "pt": ("Parado", "Ativo"), "ru": ("Остановлен", "Работает"), "ar": ("متوقف", "قيد التشغيل"),
    "hi": ("बंद", "चालू"),
}


def labels(tag):
    back = {"en": "Back", "zh": "返回", "b+zh+Hant": "返回", "ja": "戻る", "ko": "뒤로",
            "de": "Zurück", "fr": "Retour", "es": "Atrás", "it": "Indietro", "pt": "Voltar",
            "ru": "Назад", "ar": "رجوع", "hi": "वापस"}
    stopped, running = STATUS.get(tag, STATUS["en"])
    return dict(zip(FIELDS, TEXT.get(tag, TEXT["en"]), strict=True), stopped=stopped, running=running, back=back.get(tag, "Back"))
