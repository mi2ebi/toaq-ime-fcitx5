#include "toaq.h"
#include <fcitx/addonfactory.h>
#include <fcitx/addonmanager.h>
#include <fcitx/inputcontext.h>
#include <fcitx/inputcontextmanager.h>
#include <fcitx/inputcontextproperty.h>
#include <fcitx/inputmethodengine.h>
#include <fcitx/inputpanel.h>
#include <fcitx/instance.h>
#include <string>

static std::string take(char *s) {
  std::string out = s;
  toaq_string_free(s);
  return out;
}

struct ToaqState : fcitx::InputContextProperty {
  Composer *composer = toaq_new();
  ~ToaqState() override { toaq_free(composer); }
};

class ToaqEngine : public fcitx::InputMethodEngineV2 {
public:
  ToaqEngine(fcitx::Instance *instance) {
    instance->inputContextManager().registerProperty("toaqState", &factory_);
  }

private:
  fcitx::FactoryFor<ToaqState> factory_{[](fcitx::InputContext &) {
    return new ToaqState;
  }};

  void updatePreedit(fcitx::InputContext *ic) {
    auto *composer = ic->propertyFor(&factory_)->composer;
    fcitx::Text text(
      take(toaq_preedit(composer)), fcitx::TextFormatFlag::Underline
    );
    text.setCursor(text.textLength());
    ic->inputPanel().setClientPreedit(text);
    ic->updatePreedit();
  }

  void flush(fcitx::InputContext *ic) {
    auto *composer = ic->propertyFor(&factory_)->composer;
    ic->commitString(take(toaq_flush(composer)));
    updatePreedit(ic);
  }

  void
  keyEvent(fcitx::InputMethodEntry const &, fcitx::KeyEvent &event) override {
    auto key = event.key();
    if (event.isRelease() || key.isModifier())
      return;
    auto *ic = event.inputContext();
    auto *composer = ic->propertyFor(&factory_)->composer;
    bool shortcut = key.states().testAny(
      fcitx::KeyStates{
        fcitx::KeyState::Ctrl, fcitx::KeyState::Alt, fcitx::KeyState::Super
      }
    );
    auto c = fcitx::Key::keySymToUnicode(key.sym());
    if (!shortcut && key.sym() == FcitxKey_BackSpace) {
      if (toaq_backspace(composer))
        event.filterAndAccept();
    } else if (!shortcut && c >= 0x20 && c != 0x7f) {
      auto result = toaq_feed(composer, c);
      ic->commitString(take(result.committed));
      if (result.consumed)
        event.filterAndAccept();
    } else {
      flush(ic);
    }
    updatePreedit(ic);
  }

  void reset(
    fcitx::InputMethodEntry const &, fcitx::InputContextEvent &event
  ) override {
    flush(event.inputContext());
  }
};

class ToaqEngineFactory : public fcitx::AddonFactory {
  fcitx::AddonInstance *create(fcitx::AddonManager *manager) override {
    return new ToaqEngine(manager->instance());
  }
};

FCITX_ADDON_FACTORY(ToaqEngineFactory);
