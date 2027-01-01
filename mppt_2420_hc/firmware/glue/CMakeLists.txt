zephyr_library()
zephyr_library_sources(link.c)
zephyr_library_include_directories(${APPLICATION_SOURCE_DIR}/src)
target_sources(native_simulator INTERFACE ${CMAKE_CURRENT_SOURCE_DIR}/link_host.c)
