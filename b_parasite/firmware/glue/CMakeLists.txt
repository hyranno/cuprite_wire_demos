zephyr_library()
zephyr_library_sources(soc.c bluetooth.c)
target_sources(native_simulator INTERFACE ${CMAKE_CURRENT_SOURCE_DIR}/link_host.c)
