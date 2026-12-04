symbolic_dir = 'hicolor' / 'symbolic' / 'apps'
scalable_dir = 'hicolor' / 'scalable'
scalable_apps_dir = scalable_dir / 'apps'
scalable_actions_dir = scalable_dir / 'actions'

install_data(
  symbolic_dir / 'io.github.jpadgett314.Dinghy-symbolic.svg',
  rename: application_id + '-symbolic.svg',
  install_dir: get_option('datadir') / 'icons' / symbolic_dir
)

install_data(
  scalable_apps_dir / ('@0@.svg').format(application_id),
  install_dir: get_option('datadir') / 'icons' / scalable_apps_dir
)

install_subdir(
  scalable_actions_dir,
  install_dir: get_option('datadir') / 'icons' / scalable_dir
)
