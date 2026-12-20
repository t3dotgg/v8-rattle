// Loads a program of this folder that was made as a shared library, as a server or a virtual machine loads a module, and calls its main(). This one knows neither V8 nor
// C++, so the module brings libv8.so with it.
#include <dlfcn.h>
#include <stdio.h>

int main(int argc, char** argv) {
  void* module = dlopen(argv[1], RTLD_NOW | RTLD_LOCAL);
  if (!module) return puts(dlerror()), 98;
  int (*start)(int, char**) = (int (*)(int, char**))dlsym(module, "main");
  return start(argc - 1, argv + 1);
}
