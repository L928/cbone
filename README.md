


# a command line tool to act on cmake as doxygen act on sourcecode

##  usage
```
#! comment will be added to output tree
#V Comment will be added along with the following cmake declaration
#{ Comment and enclosed lines will be added as one dovumentation block 

#}
```

Example
```
#V Create compile commands for clang-uml and other tools
set(CMAKE_EXPORT_COMPILE_COMMANDS ON)

#V Gui Backend Options
option(GUI_BACKEND "qt6 or sdl" "qt6")

#.. Policy: All build Targets must be defined here
add_subdirectory(build_targets/main_app)
add_subdirectory(build_targets/app_gui)
add_subdirectory(build_targets/unit_tests)
#.

```

# references
https://rust-cli.github.io/book/index.html
