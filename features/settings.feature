Feature: Settings
  As someone who wants Threadbear set up my way
  I want the runner's settings in one window, each saying what it's for
  So I can change the few that matter here, and ask an agent for the rest

  Background:
    Given the app is connected to a runner with the demo threads

  @settings.window
  Scenario: Settings opens on General, and another section can be picked
    When I open Settings
    Then Settings shows "general"
    When I open Settings on "models"
    Then Settings shows "models"

  # A scripted Swift app's arrow keys go only to a text box (`arrow`), so the
  # list's arrows are checked on the GPUI app.
  @settings.window @swift-pending
  Scenario: Up and down move through Settings' sections
    When I open Settings
    And I press the down arrow in Settings
    Then Settings shows "models"
    When I press the down arrow in Settings
    Then Settings shows "pools"
    When I press the up arrow in Settings
    Then Settings shows "models"

  # The Swift app's Settings is an AppKit form: a scripted click on one of its
  # controls starts a tracking loop that waits for a real mouse-up, so the
  # command never answers. Those scenarios are driven on the GPUI app only.
  @settings.general @swift-pending
  Scenario: Turning off Keep the Mac awake changes the runner's setting
    When I open Settings
    Then Settings says the Mac is kept awake
    When I press "Stop your Mac sleeping on its own while a thread is working" in Settings
    Then Settings says the Mac isn't kept awake

  # The Swift app is frozen, so it never gets this switch (AGENTS.md).
  @settings.general @swift-pending
  Scenario: Turning on full sync changes the runner's setting
    When I open Settings
    Then Settings says full sync is off
    When I press "Send tool output and diffs to your Convex deployment" in Settings
    Then Settings says full sync is on

  @settings.models @swift-pending
  Scenario: A private folder can be taken off
    When I open Settings on "models"
    Then Settings lists the private folder "~/dev/clients/acme"
    When I press "Stop keeping this folder private" in Settings
    Then Settings lists no private folders

  @settings.general @swift-pending
  Scenario: A reviewer can be taken off the list of who reviews code
    When I open Settings
    Then Settings lists the reviewers "codex, claude"
    When I press "Take Codex off the list" in Settings
    Then Settings lists the reviewers "claude"

  # Appearance's spacing (Mike picked it, 17 Nov). The Swift app is frozen, so
  # it never gets it (AGENTS.md).
  @settings.general @swift-pending
  Scenario: Compact spacing changes how Threadbear looks
    When I open Settings
    And I press "Rows and turns closer together" in Settings
    Then Settings says the spacing is compact

  # Themes replace the accent dots and Pure black (docs/specs/themes.md). The
  # Swift app is frozen, so it never gets them.
  @settings.general @swift-pending
  Scenario: An accent and Pure black from before themes become My theme, selected
    Given the settings were saved before themes, with a custom accent and Pure black
    When I open Settings
    Then Settings shows the theme "My theme" selected
    When I press "Always dark, whatever the system is set to" in Settings
    Then the window background is "#000000"
    And the accent in use is "#e8006a"

  @settings.general @swift-pending
  Scenario: Default gives the system look back, and My theme comes back and survives a relaunch
    Given the settings were saved before themes, with a custom accent and Pure black
    When I open Settings
    And I press "Always dark, whatever the system is set to" in Settings
    And I press "Use Default" in Settings
    Then Settings shows the theme "Default" selected
    And the window background is not "#000000"
    When I press "Use My theme" in Settings
    Then Settings shows the theme "My theme" selected
    And the window background is "#000000"
    When the app is quit and opened again
    And I open Settings
    Then Settings shows the theme "My theme" selected

  @settings.general @swift-pending
  Scenario: The editor refuses text that would be hard to read, and only warns about an accent
    When I open Settings
    And I press "Make a new theme, starting from the one in use" in Settings
    And I set "light.background" to "#202020" in the theme editor
    Then the theme editor cannot save
    And the theme editor says the problem is "hard to read"
    When I set "light.background" to "#ffffff" in the theme editor
    And I set "light.accent" to "#f5f5f5" in the theme editor
    Then the theme editor can save
    And the theme editor's light line says "hard to see"

  @settings.general @swift-pending
  Scenario: Deleting the theme in use goes back to Default
    When I open Settings
    And I press "Make a new theme, starting from the one in use" in Settings
    And I set "name" to "Scratch" in the theme editor
    And I press "Save this theme and use it" in Settings
    Then Settings shows the theme "Scratch" selected
    When I delete the selected theme in Settings
    Then Settings shows the theme "Default" selected
    And Settings lists the themes "Default"

  @settings.general @swift-pending
  Scenario: A copied theme can be imported, a taken name gets a 2, and a bad colour is refused
    When I open Settings
    And I import this theme in Settings
      """
      {"threadbearTheme":1,"name":"cs-dev","light":{"background":"#fff4f8","accent":"#e8006a"},"dark":{"background":"#000000","accent":"#e8006a"}}
      """
    And I import this theme in Settings
      """
      {"threadbearTheme":1,"name":"cs-dev","light":{"background":"#fff4f8","accent":"#e8006a"},"dark":{"background":"#000000","accent":"#e8006a"}}
      """
    Then Settings lists the themes "Default, cs-dev, cs-dev 2"
    When I import this theme in Settings
      """
      {"threadbearTheme":1,"name":"bad","light":{"background":null,"accent":"pink"},"dark":{"background":null,"accent":null}}
      """
    Then Settings refused the theme, saying "light.accent is not a hex colour"
    And Settings lists the themes "Default, cs-dev, cs-dev 2"
