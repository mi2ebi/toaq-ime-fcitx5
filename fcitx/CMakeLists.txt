cmake_minimum_required(VERSION 3.21)
project(fcitx5-toaq LANGUAGES CXX)

find_package(Fcitx5Core REQUIRED)
include("${FCITX_INSTALL_CMAKECONFIG_DIR}/Fcitx5Utils/Fcitx5CompilerSettings.cmake")

add_library(toaq SHARED engine.cpp)
set_target_properties(toaq PROPERTIES PREFIX "")
target_include_directories(toaq PRIVATE ../core/include)
target_link_libraries(toaq PRIVATE
  Fcitx5::Core
  "${CMAKE_CURRENT_SOURCE_DIR}/../core/target/release/libtoaq_ime.a")

install(TARGETS toaq DESTINATION "${FCITX_INSTALL_LIBDIR}/fcitx5")
install(FILES toaq-addon.conf RENAME toaq.conf
  DESTINATION "${FCITX_INSTALL_PKGDATADIR}/addon")
install(FILES toaq.conf DESTINATION "${FCITX_INSTALL_PKGDATADIR}/inputmethod")
