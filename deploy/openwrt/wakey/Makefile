include $(TOPDIR)/rules.mk

PKG_NAME:=wakey
PKG_VERSION:=0.5.0
PKG_RELEASE:=1
PKG_LICENSE:=MIT

include $(INCLUDE_DIR)/package.mk

define Package/wakey
  SECTION:=net
  CATEGORY:=Network
  TITLE:=Wakey Wake-on-LAN bridge with optional LuCI view
  DEPENDS:=+jshn
  USERID:=wakey:wakey
endef

define Package/wakey/conffiles
/etc/config/wakey
/etc/wakey.token
endef

define Build/Prepare
	mkdir -p $(PKG_BUILD_DIR)
endef

define Build/Compile
	test -x ./files/wakey-bridge
endef

define Package/wakey/install
	$(INSTALL_DIR) $(1)/usr/bin $(1)/etc/config $(1)/etc/init.d
	$(INSTALL_BIN) ./files/wakey-bridge $(1)/usr/bin/
	$(INSTALL_BIN) ./files/wakey.init $(1)/etc/init.d/wakey
	$(INSTALL_CONF) ./files/wakey.config $(1)/etc/config/wakey
	$(INSTALL_DIR) $(1)/www/luci-static/resources/view $(1)/usr/share/luci/menu.d $(1)/usr/share/rpcd/acl.d
	$(INSTALL_DATA) ./files/wakey.js ./files/wakey.css ./files/wakey.svg $(1)/www/luci-static/resources/view/
	$(INSTALL_DATA) ./files/menu.json $(1)/usr/share/luci/menu.d/luci-app-wakey.json
	$(INSTALL_DATA) ./files/acl.json $(1)/usr/share/rpcd/acl.d/luci-app-wakey.json
endef

$(eval $(call BuildPackage,wakey))
