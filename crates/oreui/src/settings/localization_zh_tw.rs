//! Built-in Traditional Chinese (Taiwan) settings text, mirroring the French additions.

/// Returns built-in zh_TW settings text for supported localization keys.
pub(super) fn chinese_text(key: &str) -> Option<&'static str> {
    Some(match key {
        "options.renderDistanceFormat" => "%s 個區塊",
        "options.cloudDistance" | "options.cloudDistance.name" => "雲層距離",
        "options.cloudDistance.description" => {
            "調整雲層的顯示距離（最多 128 個區塊），並以距離霧平滑淡出。"
        }
        "options.chat.title" | "chat.settings.title" => "聊天",
        "options.chat.title.description" => "聊天外觀、不透明度、大小與顏色",
        "chat.settings.reset" => "重設聊天設定",
        "chat.settings.reset.description" => "將所有聊天選項還原為預設值",
        "chat.settings.reset.buttonLabel" => "重設",
        "chat.settings.muteAll" => "靜音所有聊天",
        "chat.settings.muteAll.description" => "隱藏所有收到的聊天訊息",
        "chat.settings.muteEmotes" => "靜音表情動作",
        "chat.settings.muteEmotes.description" => "已儲存偏好設定；表情動作聊天過濾尚未提供",
        "chat.settings.tts" => "聊天文字轉語音",
        "chat.settings.tts.description" => "已儲存偏好設定；聊天朗讀功能尚未提供",
        "chat.settings.fontSize" => "字型大小",
        "chat.settings.fontSize.description" => "調整聊天文字的縮放比例",
        "chat.settings.lineSpacing" => "行距",
        "chat.settings.lineSpacing.description" => "設定聊天中每行之間的間距",
        "chat.settings.chatColor" => "聊天顏色",
        "chat.settings.chatColor.description" => "聊天文字的預設顏色",
        "chat.settings.mentionsColor" => "提及顏色",
        "chat.settings.mentionsColor.description" => "用於醒目標示聊天提及（@名稱）的顏色",
        "chat.settings.mentionsTarget" => "醒目標示提及",
        "chat.settings.mentionsTarget.description" => "選擇要醒目標示哪些玩家的提及",
        "chat.settings.mentionsTarget.everyone" => "所有人",
        "chat.settings.mentionsTarget.self" => "僅限我",
        "options.nametagBackgroundOpacity" => "名稱標籤背景不透明度",
        "options.nametagBackgroundOpacity.description" => {
            "調整名稱標籤背景的不透明度。0% 會隱藏背景。"
        }
        "options.chatBackgroundOpacity" => "聊天背景不透明度",
        "options.chatBackgroundOpacity.description" => "調整聊天框背景的不透明度",
        "options.notificationDuration.Chat" => "聊天通知持續時間",
        "options.notificationDuration.Chat.description" => "聊天通知在 HUD 上保持顯示的時間",
        "Chat Position" => "聊天位置",
        "Chat Position.description" => "將聊天 HUD 放置在畫面底部或頂部",
        "Chat Input" => "聊天輸入",
        "Chat Input.description" => {
            "在遊戲畫面上的 Java 版輸入列中輸入，或使用 Bedrock 版的完整聊天畫面"
        }
        "Bottom" => "底部",
        "Top" => "頂部",
        "hbui.Settings.category.controls" | "options.controls" | "options.group.input" => "控制",
        "hbui.Settings.category.social" | "options.social" => "社交",
        "hbui.Settings.category.general" => "一般",
        "Updates" => "更新",
        "Shaders" => "光影",
        "Mods" => "模組",
        "Server" => "伺服器",
        "Discord" | "discord.settings.title" => "Discord",
        "discord.settings.description" => "控制 Cinnabar 與 Discord 桌面應用程式分享的內容",
        "discord.settings.enabled" => "Discord 動態狀態",
        "discord.settings.enabled.description" => {
            "將你目前的 Cinnabar 活動發布到 Discord 桌面應用程式"
        }
        "discord.settings.details.title" => "活動詳細資訊",
        "discord.settings.details.description" => "選擇 Discord 活動卡片可顯示哪些選用資訊",
        "discord.settings.serverDetails" => "顯示伺服器與世界詳細資訊",
        "discord.settings.serverDetails.description" => "在活動卡片中顯示伺服器位址或本機世界名稱",
        "discord.settings.partySize" => "顯示隊伍人數",
        "discord.settings.partySize.description" => "在可用時顯示目前與最大玩家人數",
        "discord.settings.allowJoins" => "允許透過 Discord 加入",
        "discord.settings.allowJoins.description" => {
            "讓 Discord 好友透過活動卡片加入並傳送加入請求"
        }
        "discord.settings.timestamp" => "顯示經過時間",
        "discord.settings.timestamp.description" => "顯示你已在目前活動中停留多久",
        "discord.settings.reset" => "重設 Discord 設定",
        "discord.settings.reset.description" => "將所有 Discord 選項還原為預設值",
        "discord.settings.reset.buttonLabel" => "重設",
        "color.white" => "白色",
        "color.green" => "綠色",
        "color.aqua" => "水藍色",
        "color.red" => "紅色",
        "color.light_purple" => "淺紫色",
        "color.yellow" => "黃色",
        "color.gold" => "金色",
        "color.gray" => "灰色",
        "color.dark_gray" => "深灰色",
        "color.blue" => "藍色",
        "color.dark_green" => "深綠色",
        "color.dark_aqua" => "深水藍色",
        "color.dark_purple" => "深紫色",
        "color.dark_red" => "深紅色",
        "color.dark_blue" => "深藍色",
        "color.black" => "黑色",
        "options.on" | "On" | "gui.yes" | "True" | "true" => "開啟",
        "options.off" | "Off" | "gui.no" | "False" | "false" => "關閉",
        "Automatic" => "自動",
        "Low" => "低",
        "Medium" => "中",
        "High" => "高",
        "Reset" => "重設",
        "Open" => "開啟",
        "View" => "檢視",
        "Clear data" => "清除資料",
        "Sign In" => "登入",
        "Sign Out" => "登出",
        "Unassigned" => "未指派",

        "options.cinnabar.advanced" => "進階",
        "options.renderClouds" => "顯示雲層",
        "options.renderClouds.description" => "在天空中顯示雲層。",
        "options.showExactServerPing" => "顯示確切伺服器延遲",
        "options.showExactServerPing.description" => "以毫秒顯示伺服器延遲，而非低、中或高。",
        "options.oreuiDarkMode" => "深色模式",
        "options.oreuiDarkMode.description" => "在選單、設定與對話方塊中使用深色介面。",
        "options.framerateLimit.description" => {
            "選擇 FPS 上限或無限制。垂直同步或可變更新率仍可能降低影格率。"
        }
        "options.framerateLimit.max" => "無限制",
        "options.fullscreen" => "全螢幕",
        "options.fullscreen.description" => "開啟或關閉全螢幕顯示",
        "options.guiScale.optionName.name" => "介面縮放調整",
        "options.guiScale.optionName.description" => {
            "選擇 HUD 與其他介面元素的大小，讓它們在不同裝置上更容易使用"
        }
        "options.guiScale.disabled" => "此螢幕不支援介面縮放，可能是因為解析度過低。",
        "options.guiAccessibilityScaling.name" => "超大新介面",
        "options.guiAccessibilityScaling.description" => "放大介面以提升清晰度並方便閱讀",

        "options.cinnabar.worldsFolder" => "世界資料夾",
        "options.cinnabar.worldsFolder.description" => "你的世界儲存的位置",
        "options.cinnabar.resourcePacksFolder" => "資源包資料夾",
        "options.cinnabar.resourcePacksFolder.description" => "你匯入的資源包存放的位置",
        "options.cinnabar.shaderPacksFolder" => "光影包資料夾",
        "options.cinnabar.shaderPacksFolder.description" => {
            "將 Java 版光影包放在這裡，或直接拖放到此視窗"
        }
        "options.cinnabar.openFolder.buttonLabel" => "開啟資料夾",
        "options.cinnabar.shaderOptions" => "光影包設定",
        "options.cinnabar.shaderOptions.description" => {
            "所選光影包本身的選項。套用後將重新載入光影包。"
        }
        "options.cinnabar.shaderOptions.buttonLabel" => "光影選項…",

        "options.f5SelfVisuals" | "options.f5SelfVisuals.name" => "第三人稱自身視覺效果",
        "options.showOtherPlayerCosmetics" => "顯示其他玩家的裝飾",
        "options.showOtherPlayerCosmetics.description" => {
            "顯示其他玩家裝備的裝飾、夥伴與特效。你自己的裝飾仍會保持顯示。"
        }
        "options.f5SelfVisuals.description" => {
            "在第三人稱視角中，於你自己的玩家頭上顯示名稱標籤、分數、徽章與狀態。"
        }
        "options.estheticTab" | "options.estheticTab.name" => "美化 Tab 列表（Lunar 風格）",
        "options.estheticTab.description" => {
            "顯示具有伺服器 MOTD 與延遲指示的美化 Lunar 風格玩家列表。"
        }

        "menu.settings" | "hbui.Settings.title" => "設定",
        "menu.video.tab.title" | "options.video" => "視訊",
        "menu.video.tab.description" => "調整圖形與視覺品質",
        "menu.video.group.general" => "一般",
        "menu.video.group.general.description" => "常用視訊設定",
        "menu.video.group.performance" => "圖形、效能與版面配置",
        "menu.video.group.performance.description" => "控制 Minecraft 的外觀與執行方式",
        "menu.video.group.customization" => "畫面自訂",
        "menu.video.group.customization.description" => "不受干擾地建造、直播或擷取畫面",
        "menu.video.group.accessibility" => "協助工具：視訊",
        "menu.video.group.accessibility.description" => "讓 Minecraft 玩起來更舒適的控制選項",
        "menu.video.mode" => "模式",
        "options.graphicsModeOptions.fancy" => "精緻圖形選項",
        "options.graphicsModeOptions.simple" => "簡易圖形選項",

        "menu.accessibility.tab.title" | "options.accessibility" => "協助工具",
        "menu.accessibility.tab.description" => "Minecraft 適合每一個人，包括你",
        "menu.accessibility.tab.tts.title" => "文字轉語音",
        "menu.accessibility.tab.tts.description" => "調整螢幕文字的語音朗讀",
        "menu.accessibility.tab.gameplay.title" => "遊戲玩法",
        "menu.accessibility.tab.gameplay.description" => {
            "變更遊戲內視覺效果與鏡頭移動的協助工具選項"
        }
        "menu.accessibility.tab.ui.title" => "使用者介面",
        "menu.accessibility.tab.ui.description" => "調整遊戲介面以符合你的遊玩風格",

        "menu.keyboardAndMouse.tab.title" | "options.keyboardAndMouse" => "鍵盤與滑鼠",
        "menu.keyboardAndMouse.tab.description" => "調整輸入與按鍵配置選項",
        "menu.keyboardAndMouse.tab.mappings.title" => "鍵盤與滑鼠按鍵配置",
        "menu.keyboardAndMouse.tab.mappings.description" => "依你的玩法重新配置所有鍵盤與滑鼠按鍵",
        "menu.keyboardAndMouse.tab.macros.title" => "巨集",
        "menu.keyboardAndMouse.tab.macros.description" => {
            "使用綁定的控制鍵加上方選取的巨集修飾鍵來執行指令。選擇「無」則只使用該控制鍵。"
        }
        "options.commandMacro.placeholder" => "要執行的指令",

        "menu.controller.tab.title" | "options.controller" => "控制器",
        "menu.controller.tab.description" => "控制器的輸入選項、靈敏度設定與按鈕配置",
        "menu.controller.tab.mappings.title" => "按鈕配置",
        "menu.controller.tab.mappings.description" => "依你的玩法重新配置所有控制器按鈕",

        "menu.general.tab.title" | "options.general" => "一般",
        "menu.general.tab.description" => "各種設定，從網路設定到遊戲製作群名單",
        "menu.general.tab.pause.title" => "暫停",
        "menu.general.tab.pause.description" => "單人遊玩時稍作休息",
        "menu.general.tab.network.title" => "網路設定",
        "menu.general.tab.network.description" => "從技術與社交層面調整線上體驗",
        "menu.general.tab.miscellaneous.title" => "其他",
        "menu.general.tab.miscellaneous.description" => "不知道該放在哪裡的其他設定",
        "menu.general.tab.tutorial.title" => "教學",
        "menu.general.tab.tutorial.description" => "協助學習遊戲",
        "menu.creator.tab.title" | "options.creator" => "創作者",

        "menu.audio.tab.title" | "options.audio" => "音訊",
        "menu.audio.tab.description" => "調整音樂與音效的音量設定",

        "menu.account.tab.title" | "options.account" => "帳戶",
        "menu.account.tab.description" => "存取你的帳戶資訊",
        "menu.account.gamertag.title" => "玩家代號",
        "menu.account.changeGamertag.title" => "變更玩家代號",
        "menu.account.manageAccount.title" => "管理帳戶",
        "menu.account.privacyAndSafety.title" => "線上隱私與安全",
        "menu.account.realmMembershipInvites.title" => "管理 Realm 邀請",
        "menu.account.signOutOfMicrosoft.title" => "登出你的 Microsoft 帳戶",
        "menu.account.signIn.title" => "免費登入",
        "menu.account.changeGamertag.buttonLabel"
        | "menu.account.manageAccount.buttonLabel"
        | "menu.account.privacyAndSafety.buttonLabel" => "開啟",
        "menu.account.realmMembershipInvites.buttonLabel" => "管理",
        "menu.account.signOutOfMicrosoft.buttonLabel" => "登出",
        "menu.account.signIn.buttonLabel" => "登入",
        "menu.account.clearSignInData.buttonLabel" => "清除資料",

        "menu.language.tab.title" | "options.language" => "語言",
        "menu.language.tab.description" => "選擇你偏好的 Minecraft 語言",

        "menu.storage.tab.title" | "options.storage" => "儲存空間",
        "menu.storage.tab.description" => "管理世界、世界範本、資源包、行為包與快取資料",
        "hbui.Settings.storage.worlds.title" => "世界",
        "hbui.Settings.storage.worldTemplates.title" => "世界範本",
        "hbui.Settings.storage.resourcePacks.title" => "資源包",
        "hbui.Settings.storage.behaviorPacks.title" => "行為包",
        "storageManager.contentType.skinPacks" => "外觀包",
        "hbui.Settings.storage.cachedData.title" => "快取資料",
        "hbui.Settings.storage.emptyList.title" => "找不到%1$s",
        "hbui.Settings.storage.listHeader.delete" => "刪除",
        "playscreen.fileSize.GB" => "GB",
        "playscreen.fileSize.MB" => "MB",

        "options.globalResources" | "menu.globalpacks" | "options.resourcepacks" => "全域資源",
        "resourcePack.selected.title.packs" => "已啟用",
        "resourcePack.available.title.packs" => "我的資源包",
        "resourcePack.message.noneFound.packs" => "此裝置上沒有可用的資源包。",
        "resourcePack.selected.remove" => "停用",
        "resourcePack.available.add" => "啟用",
        "resourcePack.description.bottom.global" => {
            "資源包會由下往上套用。也就是說，若兩個資源包中有相同的素材，較上方的資源包會將其覆蓋。世界中的資源包會套用在這些全域資源包之上。這些資源僅供你使用，其他人不會看到你在此設定的資源。你的世界或你加入的世界中的資源包，會套用在這些全域資源之上。"
        }
        "gui.select" => "選取",
        "gui.clear" => "清除",
        "gui.back" => "返回",

        "options.helpCenter" => "說明中心",
        "options.helpCenter.description" => "為你所有迫切的支援問題提供解答",
        "options.attribution" => "歸屬聲明",
        "options.attribution.description" => "技術合作夥伴與系統",
        "options.licensed_content" => "授權內容",
        "options.licensed_content.description" => "Minecraft 中所有可用的授權內容",
        "options.font_license" => "字型授權",
        "options.font_license.description" => "第三方字型的授權",
        "options.helpCenter.buttonLabel"
        | "options.attribution.buttonLabel"
        | "options.licensed_content.buttonLabel" => "開啟",
        "options.font_license.buttonLabel" => "檢視",

        "options.keyboardAndMouse.resetMappings" => "重設為預設按鍵配置",
        "options.keyboardAndMouse.resetMappings.description" => {
            "將所有鍵盤與滑鼠按鍵配置還原為原始值"
        }
        "options.controller.resetMappings" => "將按鍵配置重設為預設值",
        "options.controller.resetMappings.description" => "將所有控制器按鈕配置還原為原始值",
        "options.accessibility.resetSettings"
        | "options.video.resetSettings"
        | "options.sound.resetSettings" => "重設為預設值",
        "options.accessibility.resetSettings.description" => "將所有協助工具設定與滑桿還原為原始值",
        "options.video.resetSettings.description" => "將所有視訊設定還原為原始值",
        "options.sound.resetSettings.description" => "將所有選項設為原始值",
        "options.keyboardAndMouse.resetMappings.buttonLabel"
        | "options.controller.resetMappings.buttonLabel"
        | "options.accessibility.resetSettings.buttonLabel"
        | "options.video.resetSettings.buttonLabel"
        | "options.sound.resetSettings.buttonLabel"
        | "options.key.reset.buttonLabel" => "重設",
        "controllerLayoutScreen.unassigned" => "未指派",

        "options.dev_clearAllCache" => "清除所有快取",
        "options.dev_clearDownloadeCache.name" => "清除下載快取",
        "options.dev_deleteLocalScreenshots" => "刪除本機螢幕擷取畫面",

        "menu.touch.tab.title" | "options.touch" => "觸控",
        "menu.touch.tab.description" => "觸控螢幕的輸入選項、靈敏度設定與按鈕配置",
        "hudScreen.controlCustomization.tooltip.notouch" => "請使用觸控裝置來自訂控制",
        "options.controlMode.name" => "控制模式",
        "options.controlMode.touchLabel" => "搖桿與點按互動",
        "options.controlMode.classicLabel" => "方向鍵與點按互動",
        "options.controlMode.crosshairLabel" => "搖桿與準星瞄準",
        "options.controlMode.touch.description" => {
            "拖曳搖桿來移動。拖曳其他任意位置來環顧四周。點按並按住方塊即可與其互動。"
        }
        "options.controlMode.classic.description" => {
            "點按方向箭頭來移動。拖曳其他任意位置來環顧四周。點按並按住方塊即可與其互動。"
        }
        "options.controlMode.crosshair.description" => {
            "拖曳搖桿來移動。拖曳其他任意位置來環顧四周。以準星瞄準並使用按鈕與方塊互動。"
        }
        "menu.party.tab.title" | "options.party" => "隊伍",
        "options.partyInviteReceivedFilter" => "接收邀請來源",
        "options.partyPrivacy" => "預設隱私",
        "options.partyInviteSendPrivileges" => "誰可以邀請加入你的隊伍",

        _ => return None,
    })
}
