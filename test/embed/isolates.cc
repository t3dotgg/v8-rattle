// v8-isolate.h, v8-context.h, v8-script.h, v8-snapshot.h, v8-microtask.h, v8-microtask-queue.h, v8-locker.h, v8-persistent-handle.h, v8-weak-callback-info.h, v8-traced-handle.h, v8-util.h, v8-statistics.h,
// v8-initialization.h, v8-embedder-state-scope.h, v8-external-memory-accounter.h, v8-version.h, v8-internal.h
#include <map>
#include <thread>

#include "common.h"
#include "v8-embedder-state-scope.h"
#include "v8-external-memory-accounter.h"
#include "v8-locker.h"
#include "v8-snapshot.h"
#include "v8-util.h"

using namespace v8;

namespace {

constexpr EmbedderDataTypeTag kData = 3;
Engine* engine;

void contexts(World& w) {
  section("v8-context.h");
  Isolate* isolate = w.isolate;
  Local<ObjectTemplate> global = ObjectTemplate::New(isolate);
  global->Set(isolate, "injected", w.number(5));
  Local<Context> c = Context::New(isolate, nullptr, global);
  static int here = 9;
  c->SetEmbedderData(1, w.string("embedder"));
  c->SetAlignedPointerInEmbedderData(2, &here, kData);
  printf("%s %d, fields %u, same isolate %d\n", w.text(c->GetEmbedderData(1)).c_str(), *static_cast<int*>(c->GetAlignedPointerFromEmbedderData(2, kData)), c->GetNumberOfEmbedderDataFields(), Isolate::GetCurrent() == isolate);
  Local<Object> outer;
  {
    Context::Scope scope(c);
    printf("%d %s\n", isolate->GetCurrentContext() == c, w.text(Script::Compile(c, w.string("injected + (typeof Point)")).ToLocalChecked()->Run(c)).c_str());
    outer = c->Global();
  }
  Local<Context> same = Context::New(isolate, nullptr, global, outer);
  printf("global again %d, code from strings %d", same->Global() == outer, same->IsCodeGenerationFromStringsAllowed());
  same->AllowCodeGenerationFromStrings(false);
  same->SetErrorMessageForCodeGenerationFromStrings(w.string("not here"));
  {
    Context::Scope scope(same);
    TryCatch caught(isolate);
    printf(" %d %s\n", Script::Compile(same, w.string("eval('1')")).ToLocalChecked()->Run(same).IsEmpty(), w.text(caught.Exception()).c_str());
  }
  isolate->SetModifyCodeGenerationFromStringsCallback([](Local<Context> context, Local<Value> source, bool is_code_like) -> ModifyCodeGenerationFromStringsResult {
    return {true, String::Concat(Isolate::GetCurrent(), source.As<String>(), String::NewFromUtf8Literal(Isolate::GetCurrent(), " + 100"))};
  });
  {
    Context::Scope scope(same);
    printf("modified %s\n", w.text(Script::Compile(same, w.string("eval('1')")).ToLocalChecked()->Run(same)).c_str());
  }
  // Hooks in C++. Those in JavaScript aren't in the default build.
  static int hooks[4];
  isolate->SetPromiseHook([](PromiseHookType type, Local<Promise>, Local<Value> parent) { hooks[static_cast<int>(type)] += 1 + 100 * parent->IsPromise(); });
  {
    Context::Scope scope(c);
    Script::Compile(c, w.string("Promise.resolve(1).then(x => x + 1); 0")).ToLocalChecked()->Run(c).ToLocalChecked();
    isolate->PerformMicrotaskCheckpoint();
  }
  isolate->SetPromiseHook(nullptr);
  printf("hooks %d %d %d %d\n", hooks[0], hooks[1], hooks[2], hooks[3]);
  c->DetachGlobal();
}

MaybeLocal<Module> resolve(Local<Context> context, Local<String> specifier, Local<FixedArray> attributes, Local<Module> referrer);
std::map<std::string, Global<Module>> modules;

ScriptOrigin originOf(World& w, const char* name, bool is_module) {
  Local<PrimitiveArray> options = PrimitiveArray::New(w.isolate, 1);
  options->Set(w.isolate, 0, w.string("host option"));
  return ScriptOrigin(w.string(name), 0, 0, false, 5, Local<Value>(), false, false, is_module, options);
}
Local<Module> module(World& w, const char* name, const char* text) {
  ScriptOrigin origin = originOf(w, name, true);
  ScriptCompiler::Source source(w.string(text), origin);
  Local<Module> m = ScriptCompiler::CompileModule(w.isolate, &source).ToLocalChecked();
  modules[name].Reset(w.isolate, m);
  return m;
}
MaybeLocal<Module> resolve(Local<Context> context, Local<String> specifier, Local<FixedArray> attributes, Local<Module>) {
  Isolate* isolate = Isolate::GetCurrent();
  printf("resolve %s, %d attributes\n", text(isolate, specifier).c_str(), attributes->Length());
  auto it = modules.find(text(isolate, specifier));
  if (it != modules.end()) return it->second.Get(isolate);
  isolate->ThrowError("no such module");
  return {};
}

void scripts(World& w) {
  section("v8-script.h");
  Isolate* isolate = w.isolate;
  Local<Context> context = w.context;
  ScriptOrigin origin = originOf(w, "unbound.js", false);
  const char* code = "//# sourceURL=named.js\n//# sourceMappingURL=there.map\nfunction twice(x) { return x * 2; }\ntwice(21)";
  ScriptCompiler::CachedData* cache;
  {
    ScriptCompiler::Source source(w.string(code), origin);
    Local<UnboundScript> script = ScriptCompiler::CompileUnboundScript(isolate, &source, ScriptCompiler::kEagerCompile).ToLocalChecked();
    printf("%s, %s %s %s, line %d, id %d\n", w.text(script->BindToCurrentContext()->Run(context)).c_str(), w.text(script->GetScriptName()).c_str(), w.text(script->GetSourceURL()).c_str(), w.text(script->GetSourceMappingURL()).c_str(), script->GetLineNumber(60), script->GetId() > 0);
    cache = ScriptCompiler::CreateCodeCache(script);
  }
  for (bool is_broken : {false, true}) {
    auto* copy = new uint8_t[cache->length];
    memcpy(copy, cache->data, cache->length);
    if (is_broken) copy[8] ^= 1;
    ScriptCompiler::Source source(w.string(code), origin, new ScriptCompiler::CachedData(copy, cache->length, ScriptCompiler::CachedData::BufferOwned));
    Local<Script> script = ScriptCompiler::Compile(context, &source, ScriptCompiler::kConsumeCodeCache).ToLocalChecked();
    printf("from the cache %s, rejected %d, name %s\n", w.text(script->Run(context)).c_str(), source.GetCachedData()->rejected, w.text(script->GetResourceName()).c_str());
  }
  {
    std::unique_ptr<ScriptCompiler::ConsumeCodeCacheTask> task(ScriptCompiler::StartConsumingCodeCache(isolate, std::make_unique<ScriptCompiler::CachedData>(cache->data, cache->length)));
    std::thread([&] { task->Run(); }).join();
    ScriptCompiler::Source source(w.string(code), origin, new ScriptCompiler::CachedData(cache->data, cache->length), task.release());
    printf("in the background %s\n", w.text(ScriptCompiler::Compile(context, &source, ScriptCompiler::kConsumeCodeCache).ToLocalChecked()->Run(context)).c_str());
  }
  printf("tag %d, compatible %d\n", ScriptCompiler::CachedDataVersionTag() != 0, cache->CompatibilityCheck(isolate));
  delete cache;

  struct Stream : ScriptCompiler::ExternalSourceStream {
    explicit Stream(std::vector<std::string> parts) : parts(std::move(parts)) {}
    ~Stream() override { printf("stream gone\n"); }
    size_t GetMoreData(const uint8_t** src) override {
      if (next == parts.size()) return 0;
      const std::string& it = parts[next++];
      auto* data = new uint8_t[it.size()];
      memcpy(data, it.data(), it.size());
      *src = data;
      return it.size();
    }
    std::vector<std::string> parts;
    size_t next = 0;
  };
  {
    ScriptCompiler::StreamedSource streamed(std::make_unique<Stream>(std::vector<std::string>{"var stream", "ed = 'j\xc3", "\xbc'; streamed + ", "1"}), ScriptCompiler::StreamedSource::UTF8);
    std::unique_ptr<ScriptCompiler::ScriptStreamingTask> task(ScriptCompiler::StartStreaming(isolate, &streamed));
    std::thread([&] { task->Run(); }).join();
    printf("streamed %s\n", w.text(ScriptCompiler::Compile(context, &streamed, w.string("var streamed = 'j\xc3\xbc'; streamed + 1"), origin).ToLocalChecked()->Run(context)).c_str());
  }
  {
    Local<String> names[] = {w.string("a"), w.string("b")};
    Local<Object> extension = w.run("({c: 100})").As<Object>(), extensions[] = {extension};
    ScriptCompiler::Source source(w.string("return a + b + c"), origin);
    Local<Function> f = ScriptCompiler::CompileFunction(context, &source, 2, names, 1, extensions).ToLocalChecked();
    Local<Value> args[] = {w.number(1), w.number(20)};
    printf("function %s\n", w.text(f->Call(context, Undefined(isolate), 2, args)).c_str());
    std::unique_ptr<ScriptCompiler::CachedData> its(ScriptCompiler::CreateCodeCacheForFunction(f));
    printf("its cache %d\n", its && its->length > 0);
  }

  section("modules");
  isolate->SetHostInitializeImportMetaObjectCallback([](Local<Context> context, Local<Module>, Local<Object> meta) { meta->Set(context, String::NewFromUtf8Literal(Isolate::GetCurrent(), "url"), String::NewFromUtf8Literal(Isolate::GetCurrent(), "embed://")).Check(); });
  isolate->SetHostImportModuleDynamicallyCallback([](Local<Context> context, Local<Data> options, Local<Value> name, Local<String> specifier, Local<FixedArray>) -> MaybeLocal<Promise> {
    Isolate* isolate = Isolate::GetCurrent();
    printf("import(%s) from %s with %s\n", text(isolate, specifier).c_str(), text(isolate, name).c_str(), text(isolate, options.As<PrimitiveArray>()->Get(isolate, 0)).c_str());
    Local<Promise::Resolver> r = Promise::Resolver::New(context).ToLocalChecked();
    Local<Module> m = modules[text(isolate, specifier)].Get(isolate);
    if (m->GetStatus() == Module::kUninstantiated) m->InstantiateModule(context, resolve).Check();
    (void)m->Evaluate(context).ToLocalChecked();
    r->Resolve(context, m->GetModuleNamespace()).Check();
    return r->GetPromise();
  });
  const std::vector<Local<String>> exported = {w.string("default"), w.string("made")};
  Local<Module> synthetic = Module::CreateSyntheticModule(isolate, w.string("synthetic"), std::span<const Local<String>>(exported.begin(), exported.end()), [](Local<Context> context, Local<Module> module) -> MaybeLocal<Promise> {
    Isolate* isolate = Isolate::GetCurrent();
    module->SetSyntheticModuleExport(isolate, String::NewFromUtf8Literal(isolate, "made"), Number::New(isolate, 77)).Check();
    module->SetSyntheticModuleExport(isolate, String::NewFromUtf8Literal(isolate, "default"), String::NewFromUtf8Literal(isolate, "it")).Check();
    Local<Promise::Resolver> done = Promise::Resolver::New(context).ToLocalChecked();
    done->Resolve(context, Undefined(isolate)).Check();
    return done->GetPromise();
  });
  modules["synthetic"].Reset(isolate, synthetic);
  module(w, "lib", "import {made} from 'synthetic'; export const x = made + 1; export let count = 0; export function up() { count++; }");
  Local<Module> main = module(w, "main", "import it, {made as m} from 'synthetic';\nimport * as lib from 'lib' with {type: 'js'};\nlib.up(); globalThis.result = [it, m, lib.x, lib.count, import.meta.url].join(' '); export default result; await null; const late = await import('lib'); globalThis.result += ' ' + late.count;");
  printf("%d requests, source text %d synthetic %d, status %d\n", main->GetModuleRequests()->Length(), main->IsSourceTextModule(), synthetic->IsSyntheticModule(), main->GetStatus());
  Local<ModuleRequest> request = main->GetModuleRequests()->Get(1).As<ModuleRequest>();
  printf("%s at %d, attributes %d", w.text(request->GetSpecifier()).c_str(), request->GetSourceOffset(), request->GetImportAttributes()->Length());
  Location at = main->SourceOffsetToLocation(request->GetSourceOffset());
  printf(", %d:%d\n", at.GetLineNumber(), at.GetColumnNumber());
  {
    TryCatch caught(isolate);
    printf("%d", main->InstantiateModule(context, resolve).FromMaybe(false));
    if (caught.HasCaught()) printf(" %s", w.text(caught.Exception()).c_str());
    printf(" %d, async %d\n", main->GetStatus(), main->IsGraphAsync());
    Local<Promise> p = main->Evaluate(context).ToLocalChecked().As<Promise>();
    isolate->PerformMicrotaskCheckpoint();
    printf("%d %d, %s, default %s\n", main->GetStatus(), p->State(), w.text(w.run("result")).c_str(), w.text(main->GetModuleNamespace().As<Object>()->Get(context, w.string("default"))).c_str());
  }
  Local<Module> bad = module(w, "bad", "import 'nowhere'"), broken = module(w, "broken", "throw 'inside'");
  {
    TryCatch caught(isolate);
    printf("%d %s\n", bad->InstantiateModule(context, resolve).IsNothing(), w.text(caught.Exception()).c_str());
  }
  broken->InstantiateModule(context, resolve).Check();
  Local<Promise> rejected = broken->Evaluate(context).ToLocalChecked().As<Promise>();
  printf("%d %d %s\n", rejected->State(), broken->GetStatus(), w.text(broken->GetException()).c_str());
  modules.clear();
}

std::string log_;
void microtasks(World& w) {
  section("v8-microtask-queue.h, v8-promise.h: hooks");
  Isolate* isolate = w.isolate;
  isolate->SetPromiseRejectCallback([](PromiseRejectMessage message) { log_ += "reject " + std::to_string(message.GetEvent()) + (message.GetValue().IsEmpty() ? "" : " " + text(Isolate::GetCurrent(), message.GetValue())) + "; "; });
  w.run("p = Promise.reject('r'); p.catch(() => 0); q = new Promise((a, b) => { a(1); b(2); a(3); }); 0");
  isolate->PerformMicrotaskCheckpoint();
  printf("%s\n", log_.c_str());
  log_.clear();
  isolate->SetMicrotasksPolicy(MicrotasksPolicy::kExplicit);
  w.global("add", Function::New(w.context, [](const FunctionCallbackInfo<Value>& info) { log_ += text(info.GetIsolate(), info[0]) + ";"; }, Local<Value>(), 1).ToLocalChecked());
  isolate->EnqueueMicrotask(w.run("(() => add('function'))").As<Function>());
  isolate->EnqueueMicrotask([](void* data) { log_ += static_cast<const char*>(data); }, const_cast<char*>("pointer;"));
  isolate->AddMicrotasksCompletedCallback([](Isolate*, void*) { log_ += "completed;"; });
  printf("policy %d, '%s'", static_cast<int>(isolate->GetMicrotasksPolicy()), log_.c_str());
  { MicrotasksScope scope(w.context, MicrotasksScope::kDoNotRunMicrotasks); printf(" depth %d", MicrotasksScope::GetCurrentDepth(isolate)); }
  isolate->PerformMicrotaskCheckpoint();
  printf(" '%s'\n", log_.c_str());
  log_.clear();
  { MicrotasksScope scope(w.context, MicrotasksScope::kRunMicrotasks); w.run("Promise.resolve().then(() => add('scoped'))"); printf("'%s'", log_.c_str()); }
  printf(" '%s'\n", log_.c_str());
  isolate->SetMicrotasksPolicy(MicrotasksPolicy::kAuto);
}

struct Holder { int number; Global<Object> object; };
void handles(World& w) {
  section("v8-persistent-handle.h, v8-weak-callback-info.h, v8-util.h");
  Isolate* isolate = w.isolate;
  static int first, second;
  auto* holder = new Holder{42, {}};
  Global<Value> strong(isolate, w.string("strong"));
  Global<Value> moved = std::move(strong), copy(isolate, moved);
  Eternal<String> eternal(isolate, w.string("eternal"));
  printf("%d %d %s %d %s %d\n", strong.IsEmpty(), moved.IsEmpty(), w.text(moved.Get(isolate)).c_str(), moved == copy, w.text(eternal.Get(isolate)).c_str(), moved.WrapperClassId());
  std::map<int, Global<Object>> all;
  {
    HandleScope scope(isolate);
    Local<Object> o = Object::New(isolate), kept = Object::New(isolate);
    kept->Set(w.context, w.string("k"), w.number(1)).Check();
    holder->object.Reset(isolate, o);
    holder->object.SetWeak(holder, [](const WeakCallbackInfo<Holder>& info) {
      first += info.GetParameter()->number;
      info.GetParameter()->object.Reset();
      info.SetSecondPassCallback([](const WeakCallbackInfo<Holder>& info) { second += info.GetParameter()->number, delete info.GetParameter(); });
    }, WeakCallbackType::kParameter);
    all[0].Reset(isolate, o), all[1].Reset(isolate, kept);
    all[0].SetWeak();
    w.global("kept", kept);
  }
  printf("weak %d %d\n", holder->object.IsWeak(), all[1].IsWeak());
  {
    // No handle of this function's own keeps it.
    isolate->RequestGarbageCollectionForTesting(Isolate::kFullGarbageCollection);
    isolate->RequestGarbageCollectionForTesting(Isolate::kFullGarbageCollection);
  }
  while (platform::PumpMessageLoop(engine->platform.get(), isolate)) {}
  printf("called %d %d, gone %d %d\n", first, second, all[0].IsEmpty(), all[1].IsEmpty());
  using Kept = GlobalValueMap<int, Object, DefaultGlobalMapTraits<int, Object>>;
  Kept map(isolate);
  map.Set(1, w.run("({n: 1})").As<Object>()), map.Set(2, w.run("({n: 2})").As<Object>());
  printf("map %zu %d %s\n", map.Size(), map.Contains(3), w.text(map.Get(2)->Get(w.context, w.string("n"))).c_str());
  map.Remove(1), map.Clear();
}

void isolates(World& w) {
  section("v8-isolate.h, v8-statistics.h, v8-initialization.h");
  Isolate* isolate = w.isolate;
  HeapStatistics heap;
  isolate->GetHeapStatistics(&heap);
  printf("%d %d %d, contexts %zu, zap %zu\n", heap.used_heap_size() > 0, heap.used_heap_size() <= heap.total_heap_size(), heap.heap_size_limit() > heap.total_heap_size(), heap.number_of_native_contexts(), heap.does_zap_garbage());
  for (size_t i = 0; i < isolate->NumberOfHeapSpaces(); i++) {
    HeapSpaceStatistics space;
    printf("%d %s, ", isolate->GetHeapSpaceStatistics(&space, i), space.space_name());
  }
  HeapCodeStatistics code;
  printf("\ncode %d, tracked %d, kinds %d\n", isolate->GetHeapCodeAndMetadataStatistics(&code), isolate->NumberOfTrackedHeapObjectTypes() > 0, code.external_script_source_size() == 0);
  SharedMemoryStatistics shared;
  V8::GetSharedMemoryStatistics(&shared);
  printf("shared %d\n", shared.read_only_space_size() > 0);
  static int prologues, epilogues;
  isolate->AddGCPrologueCallback([](Isolate*, GCType type, GCCallbackFlags, void* data) { *static_cast<int*>(data) += type == kGCTypeMarkSweepCompact; }, &prologues);
  isolate->AddGCEpilogueCallback([](Isolate*, GCType, GCCallbackFlags) { epilogues++; });
  isolate->RequestGarbageCollectionForTesting(Isolate::kFullGarbageCollection);
  isolate->RequestGarbageCollectionForTesting(Isolate::kMinorGarbageCollection);
  printf("collected %d %d\n", prologues, epilogues);
  isolate->SetData(0, &heap);
  printf("data %d of %u, %d\n", isolate->GetData(0) == &heap, Isolate::GetNumberOfDataSlots(), isolate->IsInUse());
  static std::string used;
  isolate->SetUseCounterCallback([](Isolate*, Isolate::UseCounterFeature feature) { used += std::to_string(feature) + " "; });
  w.run("(function() { 'use strict'; })(); new Date().getYear(); /a/y.exec('a'); 0");
  printf("features %s\n", used.empty() ? "none" : "some");
  isolate->MemoryPressureNotification(MemoryPressureLevel::kModerate);
  isolate->SetPriority(Isolate::Priority::kBestEffort), isolate->SetPriority(Isolate::Priority::kUserBlocking);
  isolate->SetBatterySaverMode(true), isolate->SetMemorySaverMode(false), isolate->SetIdle(true), isolate->SetIdle(false), isolate->SetIsLoading(false), isolate->DateTimeConfigurationChangeNotification();
  void* start;
  size_t bytes;
  isolate->GetCodeRange(&start, &bytes);
  const void* embedded = nullptr;
  size_t embedded_bytes = 0;
  isolate->GetEmbeddedCodeRange(&embedded, &embedded_bytes);
  printf("code range %d %d %d, locale %s\n", start != nullptr, bytes > 0, embedded && embedded_bytes > 0, isolate->GetDefaultLocale().c_str());
  ExternalMemoryAccounter accounter;
  accounter.Increase(isolate, 1000), accounter.Decrease(isolate, 400), accounter.Update(isolate, 400), accounter.Decrease(isolate, 1000);
  {
    EmbedderStateScope state(isolate, w.context, EmbedderStateTag::EMPTY);
    Isolate::AllowJavascriptExecutionScope allow(isolate);
    Isolate::SuppressMicrotaskExecutionScope suppress(isolate);
    w.eval("'inside'");
  }
  {
    Isolate::DisallowJavascriptExecutionScope no(isolate, Isolate::DisallowJavascriptExecutionScope::THROW_ON_FAILURE);
    TryCatch caught(isolate);
    printf("%d %s\n", Script::Compile(w.context, w.string("1")).ToLocalChecked()->Run(w.context).IsEmpty(), w.text(caught.Exception()).c_str());
  }
  isolate->SetContinuationPreservedEmbedderDataV2(w.string("preserved"));
  printf("%s\n", w.text(isolate->GetContinuationPreservedEmbedderDataV2().As<Value>()).c_str());
  isolate->SetContinuationPreservedEmbedderDataV2(Undefined(isolate));
  printf("sandbox %d %d %d, version %s %d.%d\n", V8::IsSandboxConfiguredSecurely(), V8::GetSandboxSizeInBytes() > 0, V8::GetSandboxReservationSizeInBytes() >= V8::GetSandboxSizeInBytes(), V8::GetVersion(), V8_MAJOR_VERSION, V8_MINOR_VERSION);
  isolate->LowMemoryNotification();

  section("measuring memory");
  struct Delegate : MeasureMemoryDelegate {
    bool ShouldMeasure(Local<Context> context) override { return asked++, true; }
    void MeasurementComplete(Result result) override { printf("measured %zu contexts, %zu sizes, %d, asked %d\n", result.contexts.size(), result.sizes_in_bytes.size(), result.unattributed_size_in_bytes > 0, asked > 0); }
    int asked = 0;
  };
  printf("%d\n", isolate->MeasureMemory(std::make_unique<Delegate>(), MeasureMemoryExecution::kEager));
}

void lockers() {
  section("v8-locker.h");
  auto allocator = std::unique_ptr<ArrayBuffer::Allocator>(ArrayBuffer::Allocator::NewDefaultAllocator());
  Isolate::CreateParams params;
  params.array_buffer_allocator = allocator.get();
  params.constraints.ConfigureDefaultsFromHeapSize(1 << 20, 64 << 20);
  Isolate* isolate = Isolate::New(params);
  Global<Context> context;
  int sum = 0;
  {
    Locker lock(isolate);
    Isolate::Scope scope(isolate);
    HandleScope handles(isolate);
    context.Reset(isolate, Context::New(isolate));
    Context::Scope entered(context.Get(isolate));
    Script::Compile(context.Get(isolate), String::NewFromUtf8Literal(isolate, "n = 0")).ToLocalChecked()->Run(context.Get(isolate)).ToLocalChecked();
    printf("%d\n", Locker::IsLocked(isolate));
  }
  std::vector<std::thread> threads;
  for (int t = 0; t < 4; t++)
    threads.emplace_back([&] {
      for (int i = 0; i < 50; i++) {
        Locker lock(isolate);
        Isolate::Scope scope(isolate);
        HandleScope handles(isolate);
        Local<Context> c = context.Get(isolate);
        Context::Scope entered(c);
        sum = Script::Compile(c, String::NewFromUtf8Literal(isolate, "++n")).ToLocalChecked()->Run(c).ToLocalChecked()->Int32Value(c).FromJust();
        if (i % 10 == 0) { Unlocker unlock(isolate); std::this_thread::yield(); }
      }
    });
  for (std::thread& it : threads) it.join();
  printf("%d\n", sum);
  {
    Locker lock(isolate);
    Isolate::Scope scope(isolate);
    const NearHeapLimitCallback more = [](void*, size_t current, size_t) { return current * 2; };
    isolate->AddNearHeapLimitCallback(more, nullptr), isolate->RemoveNearHeapLimitCallback(more, 0);
    context.Reset();
  }
  isolate->Dispose();
}

void addNumber(const FunctionCallbackInfo<Value>& info) { info.GetReturnValue().Set(info[0].As<Number>()->Value() + 1000); }

void snapshots() {
  section("v8-snapshot.h");
  const intptr_t references[] = {reinterpret_cast<intptr_t>(addNumber), 0};
  auto allocator = std::unique_ptr<ArrayBuffer::Allocator>(ArrayBuffer::Allocator::NewDefaultAllocator());
  Isolate::CreateParams params;
  params.array_buffer_allocator = allocator.get();
  params.external_references = references;
  StartupData blob;
  size_t with_state, number;
  {
    SnapshotCreator creator(params);
    Isolate* isolate = creator.GetIsolate();
    {
      HandleScope scope(isolate);
      Local<Context> plain = Context::New(isolate), context = Context::New(isolate);
      Context::Scope entered(context);
      context->Global()->Set(context, String::NewFromUtf8Literal(isolate, "add"), FunctionTemplate::New(isolate, addNumber)->GetFunction(context).ToLocalChecked()).Check();
      Script::Compile(context, String::NewFromUtf8Literal(isolate, "state = {list: [1, 2, 3], f(x) { return add(x) + this.list.length; }}; class Kept { #x = 5; get x() { return this.#x; } }; new Kept().x")).ToLocalChecked()->Run(context).ToLocalChecked();
      Local<ObjectTemplate> t = ObjectTemplate::New(isolate);
      t->SetInternalFieldCount(1);
      Local<Object> o = t->NewInstance(context).ToLocalChecked();
      static int in_field = 123;
      o->SetAlignedPointerInInternalField(0, &in_field, kData);
      context->Global()->Set(context, String::NewFromUtf8Literal(isolate, "wrapped"), o).Check();
      creator.SetDefaultContext(plain);
      with_state = creator.AddContext(context, SerializeInternalFieldsCallback([](Local<Object> holder, int index, void* data) -> StartupData {
        const int value = *static_cast<int*>(holder->GetAlignedPointerFromInternalField(index, kData));
        auto* text = new char[4];
        memcpy(text, &value, 4);
        return {text, 4};
      }));
      number = creator.AddData(context, Number::New(isolate, 6.5));
    }
    blob = creator.CreateBlob(SnapshotCreator::FunctionCodeHandling::kKeep);
  }
  printf("blob %d, valid %d, can be rehashed %d\n", blob.raw_size > 0, blob.IsValid(), blob.CanBeRehashed());
  params.snapshot_blob = &blob;
  Isolate* isolate = Isolate::New(params);
  {
    Isolate::Scope scope(isolate);
    HandleScope handles(isolate);
    static int back;
    Local<Context> context = Context::FromSnapshot(isolate, with_state, DeserializeInternalFieldsCallback([](Local<Object> holder, int index, StartupData payload, void*) { memcpy(&back, payload.data, 4), holder->SetAlignedPointerInInternalField(index, &back, kData); })).ToLocalChecked();
    Context::Scope entered(context);
    printf("%s, field %d, data %g\n", text(isolate, Script::Compile(context, String::NewFromUtf8Literal(isolate, "state.f(7) + ' ' + new Kept().x + ' ' + typeof wrapped")).ToLocalChecked()->Run(context).ToLocalChecked()).c_str(), back, context->GetDataFromSnapshotOnce<Number>(number).ToLocalChecked()->Value());
  }
  isolate->Dispose();
  delete[] blob.data;
}

}  // namespace

int main(int argc, char** argv) {
  Engine its(argv[0], "--expose-gc --single-threaded-gc");
  engine = &its;
  {
    World w;
    contexts(w), scripts(w), microtasks(w), handles(w), isolates(w);
  }
  lockers(), snapshots();
}
