// v8-value-serializer.h and v8-wasm.h: classes whose virtual functions the library calls with values, buffers and `Maybe`s, results that are vectors, spans and pairs, and
// callbacks that are a std::function of the program.
#include <chrono>
#include <map>
#include <thread>
#include <variant>

#include "common.h"

using namespace v8;

namespace {

// (module (import "m" "f" (func $f (param i32) (result i32))) (memory (export "memory") 1 4) (func (export "run") (param i32) (result i32) local.get 0 call $f i32.const 1 i32.add))
const uint8_t kModule[] = {0, 'a', 's', 'm', 1, 0, 0, 0, 1, 6, 1, 0x60, 1, 0x7f, 1, 0x7f, 2, 7, 1, 1, 'm', 1, 'f', 0, 0, 3, 2, 1, 0, 5, 4, 1, 1, 1, 4,
                           7, 16, 2, 6, 'm', 'e', 'm', 'o', 'r', 'y', 2, 0, 3, 'r', 'u', 'n', 0, 1, 10, 11, 1, 9, 0, 0x20, 0, 0x10, 0, 0x41, 1, 0x6a, 0x0b};

struct Writer : ValueSerializer::Delegate {
  explicit Writer(World& w) : w(w) {}
  void ThrowDataCloneError(Local<String> message) override { w.isolate->ThrowException(Exception::Error(w.string(("clone: " + w.text(message)).c_str()))); }
  bool HasCustomHostObject(Isolate*) override { return true; }
  Maybe<bool> IsHostObject(Isolate* isolate, Local<Object> object) override { return object->HasRealNamedProperty(isolate->GetCurrentContext(), w.string("host")); }
  Maybe<bool> WriteHostObject(Isolate* isolate, Local<Object> object) override {
    if (!object->HasRealNamedProperty(w.context, w.string("host")).FromJust()) return Delegate::WriteHostObject(isolate, object);  // the library's own: it throws
    int32_t n = object->Get(w.context, w.string("host")).ToLocalChecked()->Int32Value(w.context).FromJust();
    if (n < 0) return Nothing<bool>();
    to->WriteUint32(n), to->WriteUint64(uint64_t{1} << 40 | n), to->WriteDouble(n / 4.0), to->WriteRawBytes("raw", 3);
    return Just(true);
  }
  Maybe<uint32_t> GetSharedArrayBufferId(Isolate*, Local<SharedArrayBuffer> buffer) override {
    shared.push_back(buffer->GetBackingStore());
    return Just(static_cast<uint32_t>(shared.size() - 1));
  }
  Maybe<uint32_t> GetWasmModuleTransferId(Isolate*, Local<WasmModuleObject> module) override {
    modules.push_back(std::make_unique<CompiledWasmModule>(module->GetCompiledModule()));
    return Just(static_cast<uint32_t>(modules.size() + 99));
  }
  void* ReallocateBufferMemory(void* old, size_t size, size_t* actual) override { return reallocated++, *actual = size + 16, realloc(old, *actual); }
  void FreeBufferMemory(void* buffer) override { freed++, free(buffer); }
  World& w;
  ValueSerializer* to = nullptr;
  std::vector<std::shared_ptr<BackingStore>> shared;
  std::vector<std::unique_ptr<CompiledWasmModule>> modules;
  int reallocated = 0, freed = 0;
};

struct Reader : ValueDeserializer::Delegate {
  Reader(World& w, Writer& writer) : w(w), writer(writer) {}
  MaybeLocal<Object> ReadHostObject(Isolate* isolate) override {
    uint32_t a = 0;
    uint64_t b = 0;
    double c = 0;
    const void* raw = nullptr;
    if (!from->ReadUint32(&a) || !from->ReadUint64(&b) || !from->ReadDouble(&c) || !from->ReadRawBytes(3, &raw)) return {};
    Local<Object> object = Object::New(isolate);
    char line[80];
    snprintf(line, sizeof(line), "%u %lu %g %.3s", a, b, c, static_cast<const char*>(raw));
    object->Set(w.context, w.string("read"), w.string(line)).Check();
    return object;
  }
  MaybeLocal<WasmModuleObject> GetWasmModuleFromId(Isolate* isolate, uint32_t id) override { return WasmModuleObject::FromCompiledModule(isolate, *writer.modules.at(id - 100)); }
  MaybeLocal<SharedArrayBuffer> GetSharedArrayBufferFromId(Isolate* isolate, uint32_t id) override { return SharedArrayBuffer::New(isolate, writer.shared.at(id)); }
  World& w;
  Writer& writer;
  ValueDeserializer* from = nullptr;
};

void copies(World& w) {
  section("v8-value-serializer.h");
  Isolate* isolate = w.isolate;
  // Writes the value of `source`, reads it again, and shows `look(copy)`.
  auto round = [&](const char* source, const char* look) {
    HandleScope scope(isolate);
    TryCatch caught(isolate);
    Writer writer(w);
    ValueSerializer serializer(isolate, &writer);
    writer.to = &serializer;
    serializer.WriteHeader();
    Maybe<bool> done = serializer.WriteValue(w.context, w.run(source));
    if (done.IsNothing()) return (void)printf("%s: nothing, %s\n", source, w.text(caught.Exception()).c_str());
    std::pair<uint8_t*, size_t> bytes = serializer.Release();
    std::unique_ptr<uint8_t, decltype(&free)> owner(bytes.first, free);
    Reader reader(w, writer);
    ValueDeserializer deserializer(isolate, bytes.first, bytes.second, &reader);
    reader.from = &deserializer;
    const bool has_header = deserializer.ReadHeader(w.context).FromMaybe(false);
    Local<Value> copy;
    if (!deserializer.ReadValue(w.context).ToLocal(&copy)) return (void)printf("%s: can't be read, %s\n", source, w.text(caught.Exception()).c_str());
    w.global("copy", copy);
    printf("%s: %zu bytes, header %d, version %u, buffer %d, %s\n", source, bytes.second, has_header, deserializer.GetWireFormatVersion(), writer.reallocated > 0, w.text(w.run(look)).c_str());
  };
  round("({a: 1, b: ['x', 2.5, null, undefined, true, -0], c: new Date(5), d: /a+/gi, e: 12345678901234567890n})", "JSON.stringify({a: copy.a, b: copy.b, c: copy.c, d: String(copy.d), e: String(copy.e), f: Object.is(copy.b[5], -0)})");
  round("(() => { const o = {self: null, m: new Map([[1, 'one']]), s: new Set([1, 2])}; o.self = o; o.m.set('o', o); return o; })()", "copy.self === copy && copy.m.get('o') === copy && copy.m.get(1) + copy.s.size");
  round("'a\\u1234\\ud800b'.repeat(100)", "copy.length + ' ' + copy.charCodeAt(2)");
  round("(() => { const b = new ArrayBuffer(16, {maxByteLength: 64}); new Uint8Array(b).fill(7); return [new Float64Array(b, 8), new DataView(b, 2, 4), b, new Uint16Array([1, 2, 65535])]; })()",
        "copy[0].buffer === copy[2] && copy[1].getInt16(0) + ' ' + copy[2].resizable + ' ' + copy[3]");
  round("[{host: 12}, {host: 13}]", "copy[0].read + ', ' + copy[1].read");
  round("[{host: -1}]", "0");
  round("[() => 1]", "0");
  round("new RangeError('far', {cause: {n: 1}})", "copy.name + ' ' + copy.message + ' ' + (copy instanceof RangeError) + ' ' + copy.cause.n");
  round("globalThis.shared = new SharedArrayBuffer(8); new Int32Array(shared)[1] = 5; [shared, new Int32Array(shared, 4)]", "new Int32Array(shared)[1]++; copy[1][0] + ' ' + (copy[0] !== shared)");
  w.global("bytes", Uint8Array::New(ArrayBuffer::New(isolate, sizeof(kModule)), 0, sizeof(kModule)));
  w.run("0");
  {
    Local<Uint8Array> bytes = w.context->Global()->Get(w.context, w.string("bytes")).ToLocalChecked().As<Uint8Array>();
    memcpy(static_cast<char*>(bytes->Buffer()->GetBackingStore()->Data()) + bytes->ByteOffset(), kModule, sizeof(kModule));
  }
  round("new WebAssembly.Module(bytes)", "new WebAssembly.Instance(copy, {m: {f: x => x * 2}}).exports.run(20)");

  // A buffer that moves, and the wire format without a delegate.
  {
    Local<ArrayBuffer> moved = ArrayBuffer::New(isolate, 32);
    static_cast<char*>(moved->Data())[3] = 42;
    ValueSerializer serializer(isolate);
    serializer.SetTreatArrayBufferViewsAsHostObjects(false);
    serializer.TransferArrayBuffer(7, moved);
    serializer.WriteHeader();
    Local<Array> list = Array::New(isolate, 2);
    list->Set(w.context, 0, moved).Check(), list->Set(w.context, 1, Uint8Array::New(moved, 3, 2)).Check();
    printf("written %d\n", serializer.WriteValue(w.context, list).FromMaybe(false));
    auto bytes = serializer.Release();
    std::shared_ptr<BackingStore> store = moved->GetBackingStore();
    moved->Detach(Local<Value>()).Check();
    ValueDeserializer deserializer(isolate, bytes.first, bytes.second);
    deserializer.TransferArrayBuffer(7, ArrayBuffer::New(isolate, store));
    deserializer.SetSupportsLegacyWireFormat(true);
    printf("header %d\n", deserializer.ReadHeader(w.context).FromMaybe(false));
    w.global("copy", deserializer.ReadValue(w.context).ToLocalChecked());
    printf("%zu bytes, detached %d, %s\n", bytes.second, moved->WasDetached(), w.text(w.run("copy[0].byteLength + ' ' + copy[1][0] + ' ' + (copy[1].buffer === copy[0])")).c_str());
    free(bytes.first);
  }
  {
    // One that is cut off, and the numbers alone.
    ValueSerializer serializer(isolate);
    serializer.WriteHeader(), serializer.WriteUint32(300), serializer.WriteUint64(1ull << 63), serializer.WriteDouble(-0.5), serializer.WriteRawBytes("tail", 4);
    auto bytes = serializer.Release();
    ValueDeserializer deserializer(isolate, bytes.first, bytes.second);
    deserializer.ReadHeader(w.context).Check();
    uint32_t a;
    uint64_t b;
    double c;
    const void* d;
    const bool all = deserializer.ReadUint32(&a) && deserializer.ReadUint64(&b) && deserializer.ReadDouble(&c) && deserializer.ReadRawBytes(4, &d);
    printf("%zu bytes, %d: %u %lu %g %.4s, more %d\n", bytes.second, all, a, b, c, static_cast<const char*>(d), deserializer.ReadUint32(&a));
    ValueDeserializer cut(isolate, bytes.first, 1);
    TryCatch caught(isolate);
    const bool header = cut.ReadHeader(w.context).FromMaybe(false);
    printf("cut off: %d %d %s\n", header, cut.ReadValue(w.context).IsEmpty(), w.text(caught.Exception()).c_str());
    free(bytes.first);
  }
  {
    // Immutable buffers stay where they are.
    ValueSerializer serializer(isolate, ValueSerializer::SharedImmutableArrayBufferMode::kEnabled);
    serializer.WriteHeader();
    printf("written %d, ", serializer.WriteValue(w.context, w.run("new Uint8Array([1, 2, 3])")).FromMaybe(false));
    std::vector<std::shared_ptr<BackingStore>> stores = serializer.ReleaseSharedImmutableBackingStores();
    auto bytes = serializer.Release();
    ValueDeserializer deserializer(isolate, bytes.first, bytes.second);
    deserializer.SetSharedImmutableBackingStores(std::move(stores));
    deserializer.ReadHeader(w.context).Check();
    printf("%zu bytes, %s\n", bytes.second, w.text(deserializer.ReadValue(w.context).ToLocalChecked()).c_str());
    free(bytes.first);
  }
}

template <class F>
void waitFor(World& w, Platform* platform, F is_done) {
  for (int i = 0; i < 20000 && !is_done(); i++) {
    while (platform::PumpMessageLoop(platform, w.isolate)) {}
    w.isolate->PerformMicrotaskCheckpoint();
    std::this_thread::sleep_for(std::chrono::milliseconds(1));
  }
}

void wasm(World& w, Platform* platform) {
  section("v8-wasm.h");
  Isolate* isolate = w.isolate;
  const std::span<const uint8_t> bytes(kModule);
  WasmModuleObject::CompileOptions options;
  options.builtins = WasmModuleObject::CompileOptions::Builtins::kJsString;
  options.imported_string_constants_module = "strings";
  options.source_url = "wasm://a-name";
  Local<WasmModuleObject> module = WasmModuleObject::Compile(isolate, bytes, options).ToLocalChecked();
  CompiledWasmModule compiled = module->GetCompiledModule();
  printf("%s, %zu bytes, the same %d\n", compiled.source_url().c_str(), compiled.GetWireBytesRef().size(), !memcmp(compiled.GetWireBytesRef().data(), kModule, sizeof(kModule)));
  w.global("module", module);
  w.eval("globalThis.instance = new WebAssembly.Instance(module, {m: {f: x => x + 1}}); instance.exports.run(5)");
  Local<Value> memory = w.run("instance.exports.memory");
  printf("memory %d, %zu bytes\n", memory->IsWasmMemoryObject(), memory.As<WasmMemoryObject>()->GetBuffer().As<ArrayBuffer>()->ByteLength());
  {
    OwnedBuffer owned = module->GetCompiledModule().Serialize();
    printf("serialized %d\n", owned.as_span().size() > sizeof(kModule));
  }
  Local<WasmModuleObject> again = WasmModuleObject::FromCompiledModule(isolate, compiled).ToLocalChecked();
  w.global("again", again);
  w.eval("WebAssembly.Module.exports(again).map(e => e.name + ' ' + e.kind).join()");
  {
    TryCatch caught(isolate);
    const bool is_empty = WasmModuleObject::Compile(isolate, bytes.first(20)).IsEmpty();
    printf("broken: %d %s\n", is_empty, w.text(caught.Exception()).c_str());
  }

  section("v8-wasm.h: streaming");
  static std::vector<std::shared_ptr<WasmStreaming>> streams;
  static int cached = 0;
  isolate->SetWasmStreamingCallback([](const FunctionCallbackInfo<Value>& info) { streams.push_back(WasmStreaming::Unpack(info.GetIsolate(), info.DataV2())); });
  isolate->SetWasmAsyncResolvePromiseCallback([](Isolate* isolate, Local<Context> context, Local<Promise::Resolver> resolver, Local<Value> result, WasmAsyncSuccess success) {
    printf("resolves: %d\n", success == WasmAsyncSuccess::kSuccess);
    (void)(success == WasmAsyncSuccess::kSuccess ? resolver->Resolve(context, result) : resolver->Reject(context, result));
  });
  w.context = Context::New(isolate);  // only a new one gets the functions
  Context::Scope inside(w.context);
  w.eval("globalThis.log = []; WebAssembly.instantiateStreaming(Promise.resolve('source'), {m: {f: x => -x}}).then(r => log.push(r.instance.exports.run(8)), e => log.push(String(e))); typeof WebAssembly.compileStreaming");
  waitFor(w, platform, [&] { return streams.size() == 1; });
  streams[0]->SetUrl("https://a.url/m.wasm", 20);
  for (size_t at = 0; at < sizeof(kModule); at += 7) streams[0]->OnBytesReceived(kModule + at, std::min<size_t>(7, sizeof(kModule) - at));
  streams[0]->SetMoreFunctionsCanBeSerializedCallback([](CompiledWasmModule module) { cached += 100 + module.GetWireBytesRef().empty(); });
  streams[0]->Finish({});
  waitFor(w, platform, [&] { return w.run("log.length")->Int32Value(w.context).FromJust() > 0; });
  w.eval("log.join()");
  w.eval("WebAssembly.compileStreaming('x').then(m => log.push(m), e => log.push(String(e))); WebAssembly.compileStreaming('y').then(m => log.push(m), e => log.push(String(e))); 0");
  waitFor(w, platform, [&] { return streams.size() == 3; });
  streams[1]->Abort(w.string("no more"));
  streams[2]->OnBytesReceived(reinterpret_cast<const uint8_t*>("no wasm at all"), 14);
  streams[2]->Finish({});
  waitFor(w, platform, [&] { return w.run("log.length")->Int32Value(w.context).FromJust() > 2; });
  w.eval("log.sort().join('; ')");
  // Bytes of a cache that the library refuses, so it compiles after all.
  w.eval("WebAssembly.compileStreaming('z').then(m => log.push(WebAssembly.Module.imports(m)[0].module), e => log.push(String(e))); log.length");
  waitFor(w, platform, [&] { return streams.size() == 4; });
  streams[3]->SetHasCompiledModuleBytes();
  streams[3]->OnBytesReceived(kModule, sizeof(kModule));
  streams[3]->Finish([](WasmStreaming::ModuleCachingInterface& cache) {
    const uint8_t none[100] = {1, 2, 3};
    cached += cache.GetWireBytes().size() == sizeof(kModule);
    cached += cache.SetCachedCompiledModuleBytes(none) ? 20 : 10;
  });
  waitFor(w, platform, [&] { return w.run("log.length")->Int32Value(w.context).FromJust() > 3; });
  w.eval("log[3]");
  printf("cached %d\n", cached % 100);
  streams.clear();

  section("v8-wasm.h: a compilation that starts without an isolate");
  std::string said;
  {
    WasmModuleCompilation compilation(options);
    std::thread([&] { compilation.SetUrl("u", 1), compilation.OnBytesReceived(kModule, sizeof(kModule)); }).join();
    compilation.SetMoreFunctionsCanBeSerializedCallback([](CompiledWasmModule) {});
    compilation.Finish(isolate, {}, [&](std::variant<Local<WasmModuleObject>, Local<Value>> result) {
      if (std::holds_alternative<Local<WasmModuleObject>>(result)) w.global("third", std::get<0>(result)), said = "a module";
      else said = w.text(std::get<1>(result));
    });
    waitFor(w, platform, [&] { return !said.empty(); });
  }
  printf("%s\n", said.c_str());
  w.eval("new WebAssembly.Instance(third, {m: {f: x => x}}).exports.run(1)");
  {
    WasmModuleCompilation given_up;
    given_up.OnBytesReceived(kModule, 10);
    given_up.Abort();
  }
}

}  // namespace

int main(int, char** argv) {
  Engine engine(argv[0]);
  World w;
  copies(w);
  wasm(w, engine.platform.get());
}
