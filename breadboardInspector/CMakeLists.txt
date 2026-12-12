cmake_minimum_required(VERSION 3.13)

# Need to include pico-sdk cmake support. Must happen before project.
include($ENV{PICO_SDK_PATH}/external/pico_sdk_import.cmake)

# set(PICO_SDK_FETCH_FROM_GIT off)
# include(pico_sdk_import.cmake)

set(NAME breadboardInspector)

project(${NAME} C CXX ASM)

set(CMAKE_C_STANDARD 11)
set(CMAKE_CXX_STANDARD 17)

set(CMAKE_EXPORT_COMPILE_COMMANDS ON)

pico_sdk_init()

add_executable(${NAME}
	${CMAKE_CURRENT_LIST_DIR}/src/Utils.cpp
	${CMAKE_CURRENT_LIST_DIR}/src/Main.cpp
  
)

target_include_directories(${NAME} PUBLIC ${CMAKE_CURRENT_LIST_DIR}/src)

target_link_libraries(${NAME}
	pico_stdio
	pico_stdlib
)

pico_enable_stdio_usb(${NAME} 1)
pico_enable_stdio_uart(${NAME} 0)

pico_add_extra_outputs(${NAME})
