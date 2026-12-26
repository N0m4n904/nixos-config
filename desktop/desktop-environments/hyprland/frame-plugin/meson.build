# SPDX-License-Identifier: GPL-3.0-only
project(
  'hyprland-frame',
  'cpp',
  version: '0.1',
  meson_version: '>=1.4.0',
  default_options: ['cpp_std=c++26', 'warning_level=2', 'werror=true', 'buildtype=release'],
)

frame_app_id = get_option('frame_app_id')
assert(frame_app_id != '', 'frame_app_id names the app id of the title bar windows and has no default')

frame_app_id_header = configure_file(
  input: 'src/FrameAppId.hpp.in',
  output: 'FrameAppId.hpp',
  configuration: {'FRAME_APP_ID': frame_app_id},
)

lens_height = get_option('lens_height')
bar_height = get_option('bar_height')
assert(lens_height > 0, 'lens_height sizes the lens above every window and has no default')
assert(bar_height > lens_height, 'bar_height must exceed lens_height, since the bar opens out of the lens')

frame_geometry_header = configure_file(
  input: 'src/FrameGeometry.hpp.in',
  output: 'FrameGeometry.hpp',
  configuration: {'LENS_HEIGHT': lens_height, 'BAR_HEIGHT': bar_height},
)

hyprland = dependency('hyprland').as_system()
hyprutils = dependency('hyprutils').as_system()

window_address = static_library('window-address', 'src/WindowAddress.cpp')
frame_mode = static_library('frame-mode', 'src/FrameMode.cpp')
bar_opening = static_library('bar-opening', 'src/BarOpening.cpp', frame_geometry_header)
snap_geometry = static_library('snap-geometry', 'src/SnapGeometry.cpp', dependencies: hyprutils)
placement = static_library('placement', 'src/Placement.cpp', dependencies: hyprutils)

shared_module(
  'hyprland-frame',
  'src/DecorationObjects.cpp',
  'src/DecorationRequests.cpp',
  'src/EdgeSnap.cpp',
  'src/FrameModes.cpp',
  'src/main.cpp',
  'src/MaximizeRequests.cpp',
  'src/PlacementReport.cpp',
  'src/PointerRouting.cpp',
  'src/SnapPreview.cpp',
  'src/TitleBar.cpp',
  'src/TitleBarPassElement.cpp',
  'src/TitleBars.cpp',
  'src/TopBarZone.cpp',
  'src/WindowPlacements.cpp',
  'src/WindowShadows.cpp',
  'src/X11MoveResizeRequests.cpp',
  frame_app_id_header,
  frame_geometry_header,
  link_with: [window_address, frame_mode, bar_opening, snap_geometry, placement],
  dependencies: [
    hyprland,
    dependency('glaze', method: 'cmake').as_system(),
    dependency('libdrm').as_system(),
    dependency('libinput').as_system(),
    dependency('pixman-1').as_system(),
    dependency('wayland-server').as_system(),
    dependency('xkbcommon').as_system(),
  ],
  install: true,
  install_dir: get_option('libdir'),
)

test('window address', executable('window-address-test', 'tests/WindowAddressTest.cpp', link_with: window_address))
test('frame mode', executable('frame-mode-test', 'tests/FrameModeTest.cpp', link_with: frame_mode))
test('bar opening', executable('bar-opening-test', 'tests/BarOpeningTest.cpp', frame_geometry_header, link_with: bar_opening))
test('snap geometry', executable('snap-geometry-test', 'tests/SnapGeometryTest.cpp', link_with: snap_geometry, dependencies: hyprutils))
test('placement', executable('placement-test', 'tests/PlacementTest.cpp', link_with: placement, dependencies: hyprutils))
