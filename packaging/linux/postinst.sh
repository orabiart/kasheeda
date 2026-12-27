#!/bin/sh
# deb/rpm post-install and post-remove: refresh the desktop, MIME and icon caches.
# Every tool is optional; missing ones are skipped.
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database -q /usr/share/applications || true
fi
if command -v update-mime-database >/dev/null 2>&1; then
  update-mime-database /usr/share/mime || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || true
fi

# The application id moved from ai.storyteller.kasheeda to io.github.orabiart.kasheeda. A Flatpak
# keeps an app's data folder under ~/.var/app/<id>, so an installation that also used the Flatpak
# build leaves its profile behind. Copy it to the new name once, leave the old one in place, and
# never fail the install over it.
for home in /home/* /root; do
  [ -d "$home/.var/app" ] || continue
  for id in kasheeda kasheeda.nightly-v1; do
    old="$home/.var/app/ai.storyteller.$id"
    new="$home/.var/app/io.github.orabiart.$id"
    [ -d "$old" ] || continue
    [ -e "$old/.migrated" ] && continue
    if [ -e "$new" ]; then
      cp -a "$old" "$new.bak-$(date +%Y-%m-%d)" 2>/dev/null && printf '%s\n' "copied to the new application id" >"$old/.migrated" 2>/dev/null || true
    else
      cp -a "$old" "$new" 2>/dev/null && printf '%s\n' "copied to the new application id" >"$old/.migrated" 2>/dev/null || true
    fi
  done
done
exit 0
