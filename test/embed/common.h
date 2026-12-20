// What the programs in this folder have in common: a platform, an isolate with a context, and how a value is printed. They use nothing of V8's but include/, and
// run.sh compares what they print with stock's library and with ours. So nothing here prints an address, a time or a size of the heap.
#ifndef TESTS_EMBED_COMMON_H_
#define TESTS_EMBED_COMMON_H_

#include <cstdio>
#include <cstring>
#include <memory>
#include <string>
#include <vector>

#include "libplatform/libplatform.h"
#include "v8.h"

inline void section(const char* name) { printf("== %s\n", name); }

inline std::string text(v8::Isolate* isolate, v8::Local<v8::Value> value) {
  if (value.IsEmpty()) return "(empty)";
  v8::String::Utf8Value utf8(isolate, value);
  return *utf8 ? std::string(utf8.as_view()) : "(no text)";
}

struct Engine {
  explicit Engine(const char* program, const char* flags = "") {
    setvbuf(stdout, nullptr, _IOLBF, 0);  // the lines before an abort count, too
    v8::V8::InitializeICUDefaultLocation(program);
    v8::V8::InitializeExternalStartupData(program);
    v8::V8::SetFlagsFromString(flags);
    platform = v8::platform::NewDefaultPlatform(2);
    v8::V8::InitializePlatform(platform.get());
    v8::V8::Initialize();
  }
  ~Engine() {
    v8::V8::Dispose();
    v8::V8::DisposePlatform();
  }
  std::unique_ptr<v8::Platform> platform;
};

struct Owner {
  Owner() : allocator(v8::ArrayBuffer::Allocator::NewDefaultAllocator()) {
    v8::Isolate::CreateParams params;
    params.array_buffer_allocator = allocator.get();
    isolate = v8::Isolate::New(params);
  }
  ~Owner() { isolate->Dispose(); }
  std::unique_ptr<v8::ArrayBuffer::Allocator> allocator;
  v8::Isolate* isolate;
};

struct World : Owner {
  v8::Local<v8::String> string(const char* s) { return v8::String::NewFromUtf8(isolate, s).ToLocalChecked(); }
  v8::Local<v8::Value> number(double x) { return v8::Number::New(isolate, x); }
  template <class T>
  std::string text(v8::Local<T> value) { return ::text(isolate, value.template As<v8::Value>()); }
  template <class T>
  std::string text(v8::MaybeLocal<T> value) {
    v8::Local<T> it;
    return value.ToLocal(&it) ? text(it) : "(nothing)";
  }

  // The value of a script, or the exception's text after "throws".
  v8::Local<v8::Value> run(const char* source, const char* name = "test.js") {
    v8::TryCatch caught(isolate);
    v8::ScriptOrigin origin(string(name));
    v8::Local<v8::Script> script;
    v8::Local<v8::Value> value;
    if (!v8::Script::Compile(context, string(source), &origin).ToLocal(&script) || !script->Run(context).ToLocal(&value)) return string(("throws " + text(caught.Exception())).c_str());
    return value;
  }
  void show(const char* what, v8::Local<v8::Value> value) { printf("%s: %s\n", what, text(value).c_str()); }
  void eval(const char* source) { show(source, run(source)); }
  void global(const char* name, v8::Local<v8::Value> value) { context->Global()->Set(context, string(name), value).Check(); }

  v8::Isolate::Scope inside{isolate};
  v8::HandleScope handles{isolate};
  v8::Local<v8::Context> context = v8::Context::New(isolate);
  v8::Context::Scope entered{context};
};

#endif  // TESTS_EMBED_COMMON_H_
