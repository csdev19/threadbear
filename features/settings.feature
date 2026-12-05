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

  # Windows and Linux have no menu bar, so About Threadbear sits at the foot
  # of Settings' sections there. macOS keeps it in the app menu (menus.feature).
  @settings.window @mac-pending
  Scenario: Settings opens About Threadbear where there's no menu bar
    When I open Settings
    And I press "About Threadbear" in Settings
    Then the About window opens

  # A scripted Swift app's arrow keys go only to a text box (`arrow`), so the
  # list's arrows are checked on the GPUI app.
  @settings.window
  Scenario: Up and down move through Settings' sections
    When I open Settings
    And I press the down arrow in Settings
    Then Settings shows "appearance"
    When I press the down arrow in Settings
    Then Settings shows "notifications"
    When I press the up arrow in Settings
    Then Settings shows "appearance"

  @settings.window
  Scenario: Searching Settings finds sections across tabs and jumps straight to them
    When I open Settings
    And I search Settings for "quiet"
    Then Settings search lists "Quiet inbox"
    When I press "Open Notifications settings" in Settings
    Then Settings shows "notifications"
    And Settings search is empty

  # The Swift app's Settings is an AppKit form: a scripted click on one of its
  # controls starts a tracking loop that waits for a real mouse-up, so the
  # command never answers. Those scenarios are driven on the GPUI app only.
  @settings.general
  Scenario: Turning off Keep the Mac awake changes the runner's setting
    When I open Settings
    Then Settings says the Mac is kept awake
    When I press "Stop your Mac sleeping on its own while a thread is working" in Settings
    Then Settings says the Mac isn't kept awake

  # The Swift app is frozen, so it never gets this switch (AGENTS.md).
  @settings.general
  Scenario: Turning on full sync changes the runner's setting
    When I open Settings on "devices"
    Then Settings says full sync is off
    When I press "Send tool output and diffs to your Convex deployment" in Settings
    Then Settings says full sync is on

  @settings.general
  Scenario: Turning on Quiet inbox changes the runner's setting
    When I open Settings on "notifications"
    Then Settings says Quiet inbox is off
    When I press "Archive finished threads of yours when a model judges you didn't need to see the reply" in Settings
    Then Settings says Quiet inbox is on

  @settings.models
  Scenario: A private folder can be taken off
    When I open Settings on "models"
    Then Settings lists the private folder "~/dev/clients/acme"
    When I press "Stop keeping this folder private" in Settings
    Then Settings lists no private folders

  @settings.general
  Scenario: A reviewer can be taken off the list of who reviews code
    When I open Settings on "code-review"
    Then Settings lists the reviewers "codex, claude"
    When I press "Take Codex off the list" in Settings
    Then Settings lists the reviewers "claude"

  # Appearance's spacing (Mike picked it, 17 Nov).
  @settings.general
  Scenario: Compact spacing changes how Threadbear looks
    When I open Settings on "appearance"
    And I press "Rows and turns closer together" in Settings
    Then Settings says the spacing is compact

  # Themes replace the accent dots and Pure black (docs/specs/themes.md).
  @settings.general
  Scenario: An accent and Pure black from before themes become My theme, selected
    Given the settings were saved before themes, with a custom accent and Pure black
    When I open Settings on "appearance"
    Then Settings shows the theme "My theme" selected
    When I press "Always dark, whatever the system is set to" in Settings
    Then the window background is "#000000"
    And the accent in use is "#e8006a"

  @settings.general
  Scenario: Default gives the system look back, and My theme comes back and survives a relaunch
    Given the settings were saved before themes, with a custom accent and Pure black
    When I open Settings on "appearance"
    And I press "Always dark, whatever the system is set to" in Settings
    And I press "Use Default" in Settings
    Then Settings shows the theme "Default" selected
    And the window background is not "#000000"
    When I press "Use My theme" in Settings
    Then Settings shows the theme "My theme" selected
    And the window background is "#000000"
    When the app is quit and opened again
    And I open Settings on "appearance"
    Then Settings shows the theme "My theme" selected

  @settings.general
  Scenario: The editor refuses text that would be hard to read, and only warns about an accent
    When I open Settings on "appearance"
    And I press "Make a new theme, starting from the one in use" in Settings
    And I set "light.background" to "#202020" in the theme editor
    Then the theme editor cannot save
    And the theme editor says the problem is "hard to read"
    When I set "light.background" to "#ffffff" in the theme editor
    And I set "light.accent" to "#f5f5f5" in the theme editor
    Then the theme editor can save
    And the theme editor's light line says "hard to see"

  @settings.general
  Scenario: Deleting the theme in use goes back to Default
    When I open Settings on "appearance"
    And I press "Make a new theme, starting from the one in use" in Settings
    And I set "name" to "Scratch" in the theme editor
    And I press "Save this theme and use it" in Settings
    Then Settings shows the theme "Scratch" selected
    When I delete the selected theme in Settings
    Then Settings shows the theme "Default" selected
    And Settings lists the themes "Default"

  @settings.general
  Scenario: A copied theme can be imported, a taken name gets a 2, and a bad colour is refused
    When I open Settings on "appearance"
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
