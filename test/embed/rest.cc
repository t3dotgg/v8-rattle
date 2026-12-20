// What of V8's headers neither V8's own programs use nor the other ones of this folder (tools/embed/symbols.py --used says which that is): most of it is old,
// or for one embedder.
#include <fcntl.h>
#include <sys/wait.h>
#include <unistd.h>

#include <fstream>
#include <sstream>

#include "common.h"
#include "cppgc/allocation.h"
#include "cppgc/heap-consistency.h"
#include "cppgc/platform.h"
#include "cppgc/testing.h"
#include "inspector/Debugger.h"
#include "inspector/Runtime.h"
#include "inspector/Schema.h"
#include "libplatform/v8-tracing.h"
#include "v8-cppgc.h"
#include "v8-external-memory-accounter.h"
#include "v8-fast-api-calls.h"
#include "v8-inspector.h"
#include "v8-profiler.h"

using namespace v8;

namespace {

int entropy = 0, resolved = 0;

bool fillWith(unsigned char* to, size_t length) {
  entropy++;
  for (size_t i = 0; i < length; i++) to[i] = static_cast<unsigned char>(i * 37 + 11);
  return true;
}

// Runs it in a process of its own and says how that ends. Its lines come first.
template <class F>
void inChild(const char* what, F f) {
  fflush(stdout);
  if (pid_t child = fork()) {
    int status = 0;
    waitpid(child, &status, 0);
    printf("%s: %s %d\n", what, WIFSIGNALED(status) ? "signal" : "exit", WIFSIGNALED(status) ? 1 : WEXITSTATUS(status));
  } else {
    dup2(open("/dev/null", O_WRONLY), 2);  // V8 says addresses and times there
    f();
    _exit(0);
  }
}

void ofIsolate(World& w) {
  Isolate* isolate = w.isolate;
  section("v8-isolate.h");
  printf("external %ld %ld\n", isolate->AdjustAmountOfExternalAllocatedMemory(1 << 20), isolate->AdjustAmountOfExternalAllocatedMemory(-(1 << 20)));
  isolate->SetGetExternallyAllocatedMemoryInBytesCallback([]() -> size_t { return 12345; });
  HeapStatistics numbers;
  isolate->GetHeapStatistics(&numbers);
  isolate->SetGetExternallyAllocatedMemoryInBytesCallback(nullptr);
  isolate->IsolateInBackgroundNotification();
  isolate->IsolateInForegroundNotification();
  printf("contexts gone %d\n", isolate->ContextDisposedNotification(true));
  isolate->SetIsInputHandling(true), isolate->SetIsInputHandling(false);
  printf("limit raised %d", isolate->IsHeapLimitIncreasedForDebugging());
  isolate->IncreaseHeapLimitForDebugging();
  printf(" %d", isolate->IsHeapLimitIncreasedForDebugging());
  isolate->RestoreOriginalHeapLimit();
  printf(" %d\n", isolate->IsHeapLimitIncreasedForDebugging());
  isolate->AutomaticallyRestoreInitialHeapLimit(0.6);
  printf("dead %d\n", isolate->IsDead());
  isolate->ClearCachesForTesting();
  int tries = 0;
  const bool there = isolate->RetryCustomAllocate([&] { return ++tries == 2; });
  printf("tries %d, %d\n", tries, there);
  HeapObjectStatistics object;
  printf("object statistics %d %zu\n", isolate->GetHeapObjectStatisticsAtLastGC(&object, 0), object.object_count());
  {
    IsolateGroup group = isolate->GetGroup(), other = IsolateGroup::GetDefault();
    IsolateGroup moved(std::move(group));
    group = std::move(moved);  // assigned to one that has none: V8 forgets to give back what was there
    other = group;
    printf("group %d %d\n", group == other, group == isolate->GetGroup());
  }
  isolate->SetIsJSApiWrapperNativeErrorCallback([](Isolate* isolate, Local<Object> object) { return object->InternalFieldCount() == 1; });
  {
    Local<ObjectTemplate> type = ObjectTemplate::New(isolate);
    type->SetInternalFieldCount(1);
    w.global("wrapped", type->NewInstance(w.context).ToLocalChecked());
    w.eval("typeof Error.isError == 'function' ? Error.isError(wrapped) + ' ' + Error.isError({}) : 'no isError'");
  }
  isolate->SetWasmModuleCallback(+[](Isolate* isolate, Local<Value> source) {
    printf("module from %s\n", text(isolate, source).c_str());
    if (source->IsString()) isolate->ThrowException(Exception::Error(String::NewFromUtf8Literal(isolate, "no text")));
    return source->IsString();
  });
  isolate->SetWasmInstanceCallback(+[](Isolate* isolate, Local<Value> source) { return printf("instance of %d\n", source->IsWasmModuleObject()), false; });
  w.eval("new WebAssembly.Module('a text')");
  w.eval("String(new WebAssembly.Instance(new WebAssembly.Module(new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0]))))");
  isolate->SetWasmModuleCallback(+[](const FunctionCallbackInfo<Value>& info) { return printf("again from %s\n", text(info.GetIsolate(), info[0]).c_str()), false; });
  isolate->SetWasmInstanceCallback(+[](const FunctionCallbackInfo<Value>& info) { return printf("again of %d\n", info.Length()), false; });
  w.eval("String(new WebAssembly.Instance(new WebAssembly.Module(new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0]))))");
  isolate->SetWasmModuleCallback(+[](Isolate*, Local<Value>) { return false; });
  isolate->SetWasmInstanceCallback(+[](Isolate*, Local<Value>) { return false; });
}

void ofContext(World& w) {
  Isolate* isolate = w.isolate;
  section("v8-context.h, v8-data.h, v8-debug.h, v8-script.h");
  w.context->SetErrorMessageForWasmCodeGeneration(w.string("no wasm here"));
  w.context->AllowCodeGenerationFromStrings(true);
  isolate->SetAllowWasmCodeGenerationCallback([](Local<Context>, Local<String>) { return false; });
  w.eval("new WebAssembly.Module(new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0]))");
  isolate->SetAllowWasmCodeGenerationCallback(nullptr);
  w.context->SetTemporalHostSystemUTCEpochNanosecondsCallback([](Local<Context>) -> int64_t { return 86400000000000; });
  w.eval("typeof Temporal == 'object' ? String(Temporal.Now.instant()) : 'no Temporal'");
  printf("%d %d %d\n", w.context.As<Data>()->IsContext(), DictionaryTemplate::New(isolate, MemorySpan<const std::string_view>()).As<Data>()->IsDictionaryTemplate(), w.string("s").As<Data>()->IsContext());
  Local<Function> look = Function::New(w.context, [](const FunctionCallbackInfo<Value>& info) {
                           Local<StackTrace> trace = StackTrace::CurrentStackTrace(info.GetIsolate(), 5);
                           for (int i = 0; i < trace->GetFrameCount(); i++) printf("opaque %d\n", trace->GetFrame(info.GetIsolate(), i)->IsScriptOpaque());
                         }).ToLocalChecked();
  w.global("look", look);
  for (bool is_opaque : {false, true}) {
    ScriptOrigin origin(w.string("a.js"), 0, 0, false, -1, Local<Value>(), is_opaque);
    ScriptCompiler::Source source(w.string("look(); (function nop() {})"), origin);
    Local<Script> script = ScriptCompiler::Compile(w.context, &source, ScriptCompiler::kProduceCompileHints).ToLocalChecked();
    Local<Function> nop = script->Run(w.context).ToLocalChecked().As<Function>();
    printf("nop %d %d, hints %zu\n", nop->Experimental_IsNopFunction(), look->Experimental_IsNopFunction(), script->GetProducedCompileHints().size());
  }
  isolate->SetHostImportModuleDynamicallyCallback([](Local<Context> context, Local<Data> options, Local<Value> name, Local<String> specifier, Local<FixedArray> attributes) -> MaybeLocal<Promise> {
    printf("import from %s, options %d\n", text(Isolate::GetCurrent(), name).c_str(), options->IsFixedArray());
    Local<Promise::Resolver> resolver = Promise::Resolver::New(context).ToLocalChecked();
    resolver->Resolve(context, specifier).Check();
    return resolver->GetPromise();
  });
  w.run("import('there').then(x => { globalThis.imported = x })");
  isolate->PerformMicrotaskCheckpoint();
  w.eval("imported");

  section("v8-object.h, v8-template.h, v8-function.h, v8-fast-api-calls.h");
  Local<FunctionTemplate> type = FunctionTemplate::New(isolate, [](const FunctionCallbackInfo<Value>& info) { info.GetIsolate()->ThrowException(Exception::TypeError(String::NewFromUtf8Literal(info.GetIsolate(), "thrown"))); });
  type->SetExceptionContext(ExceptionContext::kOperation);
  type->SetInterfaceName(w.string("Interface")), type->SetClassName(w.string("method"));
  isolate->SetExceptionPropagationCallback([](ExceptionPropagationMessage message) {
    printf("propagates: %d %s %s\n", static_cast<int>(message.GetExceptionContext()), text(message.GetIsolate(), message.GetInterfaceName()).c_str(), text(message.GetIsolate(), message.GetPropertyName()).c_str());
  });
  w.global("thrower", type->GetFunction(w.context).ToLocalChecked());
  w.eval("thrower()");
  isolate->SetExceptionPropagationCallback(nullptr);
  {
    int32_t ints[4] = {};
    uint32_t unsigneds[4] = {};
    float floats[4] = {};
    double doubles[4] = {};
    Local<Array> list = w.run("[1, 2, 3]").As<Array>();
    const bool a = TryToCopyAndConvertArrayToCppBuffer<CTypeInfoBuilder<int32_t>::Build().GetId(), int32_t>(list, ints, 4);
    const bool b = TryToCopyAndConvertArrayToCppBuffer<CTypeInfoBuilder<uint32_t>::Build().GetId(), uint32_t>(list, unsigneds, 4);
    const bool c = TryToCopyAndConvertArrayToCppBuffer<CTypeInfoBuilder<float>::Build().GetId(), float>(w.run("[1.5, 2.5, 3.5]").As<Array>(), floats, 4);
    const bool d = TryToCopyAndConvertArrayToCppBuffer<CTypeInfoBuilder<double>::Build().GetId(), double>(w.run("[1.25, 2.5, 3.5]").As<Array>(), doubles, 4);
    const bool e = TryToCopyAndConvertArrayToCppBuffer<CTypeInfoBuilder<int32_t>::Build().GetId(), int32_t>(list, ints, 2);
    printf("%d %d, %d %u, %d %g, %d %g, too long %d\n", a, ints[2], b, unsigneds[2], c, floats[2], d, doubles[0], e);
  }
}

struct Resource : String::ExternalOneByteStringResource {
  explicit Resource(int* gone) : gone(gone) {}
  ~Resource() override { ++*gone; }
  const char* data() const override { return "an external string of the program"; }
  size_t length() const override { return 33; }
  int* gone;
};
struct WideResource : String::ExternalStringResource {
  explicit WideResource(int* gone) : gone(gone) {}
  ~WideResource() override { ++*gone; }
  const uint16_t* data() const override { return reinterpret_cast<const uint16_t*>(u"wide \u1234 string of the program"); }
  size_t length() const override { return 28; }
  int* gone;
};

struct Graph : EmbedderGraph {
  Node* V8Node(const Local<Value>& value) override { return nullptr; }
  Node* AddNode(std::unique_ptr<Node> node) override { return nullptr; }
  void AddEdge(Node*, Node*, const char*) override {}
};

struct Codes : CodeEventHandler {
  explicit Codes(Isolate* isolate) : CodeEventHandler(isolate) {}
  void Handle(CodeEvent* event) override { events++, moved += event->GetPreviousCodeStartAddress() != 0; }
  int events = 0, moved = 0;
};

void others(World& w) {
  Isolate* isolate = w.isolate;
  section("v8-primitive.h, v8-external-memory-accounter.h");
  static int gone = 0;
  {
    HandleScope scope(isolate);
    Local<String> one = String::NewFromUtf8Literal(isolate, "an external string of the program"), two = String::NewFromTwoByte(isolate, reinterpret_cast<const uint16_t*>(u"wide \u1234 string of the program"), NewStringType::kNormal, 28).ToLocalChecked();
    w.run("gc(); gc()");
    auto* narrow = new Resource(&gone);
    auto* wide = new WideResource(&gone);
    const bool a = one->MakeExternal(narrow), b = two->MakeExternal(wide);
    if (!a) delete narrow;
    if (!b) delete wide;
    if (a) narrow->UpdateDataCache();
    if (b) wide->UpdateDataCache();
    printf("%d %d, %s\n", a, b, w.text(one).c_str());
  }
  {
    ExternalMemoryAccounter first;
    first.Increase(isolate, 1000);
    ExternalMemoryAccounter second(std::move(first)), third;
    third = std::move(second);
    third.Update(isolate, 500);
    third.Decrease(isolate, 1500);
    printf("accounted\n");
  }

  section("v8-profiler.h, v8-snapshot.h, v8-inspector.h");
  printf("%d %d\n", CpuProfileNode::kNoLineNumberInfo, CpuProfileNode::kNoColumnNumberInfo);
  {
    CpuProfiler* profiler = CpuProfiler::New(isolate);
    const CpuProfilingStatus status = profiler->StartProfiling(w.string("p"), CpuProfilingMode::kCallerLineNumbers, true, 100);
    w.run("let s = 0; for (let i = 0; i < 1e6; i++) s += i; s");
    CpuProfile* profile = profiler->StopProfiling(w.string("p"));
    printf("status %d, profile %d, at most 100 samples %d\n", static_cast<int>(status), profile != nullptr, profile->GetSamplesCount() <= 100);
    profile->Delete();
    profiler->Dispose();
  }
  {
    Graph graph;
    EmbedderGraph* as_graph = &graph;
    printf("node %d\n", as_graph->V8Node(w.string("x").As<Data>()) == nullptr);
    Codes codes(isolate);
    codes.Enable();
    w.run("function g(x) { return x * 3; } for (let i = 0; i < 1e5; i++) g(i);");
    codes.Disable();
    printf("events %d\n", codes.events > 0);
  }
  {
    v8_inspector::V8StackTraceId none, one(5, {1, 2}), pausing(6, {3, 4}, true);
    printf("%d %d %d\n", none.IsInvalid(), one.IsInvalid(), pausing.should_pause);
    namespace debugger = v8_inspector::protocol::Debugger::API;
    for (const char* it : {debugger::Paused::ReasonEnum::Ambiguous, debugger::Paused::ReasonEnum::Assert, debugger::Paused::ReasonEnum::CSPViolation, debugger::Paused::ReasonEnum::DebugCommand, debugger::Paused::ReasonEnum::DOM,
                           debugger::Paused::ReasonEnum::EventListener, debugger::Paused::ReasonEnum::Exception, debugger::Paused::ReasonEnum::Instrumentation, debugger::Paused::ReasonEnum::OOM, debugger::Paused::ReasonEnum::Other,
                           debugger::Paused::ReasonEnum::PromiseRejection, debugger::Paused::ReasonEnum::XHR, debugger::Paused::ReasonEnum::Step})
      printf("%s ", it);
    const uint8_t cbor[] = {0xd8, 0x5a, 0, 0, 0, 0};
    printf("\n%d %d %d %d %d\n", debugger::SearchMatch::fromBinary(cbor, sizeof(cbor)) == nullptr, v8_inspector::protocol::Runtime::API::RemoteObject::fromBinary(cbor, sizeof(cbor)) == nullptr,
           v8_inspector::protocol::Runtime::API::StackTrace::fromBinary(cbor, sizeof(cbor)) == nullptr, v8_inspector::protocol::Runtime::API::StackTraceId::fromBinary(cbor, sizeof(cbor)) == nullptr,
           v8_inspector::protocol::Schema::API::Domain::fromBinary(cbor, sizeof(cbor)) == nullptr);
  }
}

void snapshots() {
  section("v8-snapshot.h: the older constructors");
  const intptr_t references[] = {reinterpret_cast<intptr_t>(&fillWith), 0};
  std::unique_ptr<ArrayBuffer::Allocator> allocator(ArrayBuffer::Allocator::NewDefaultAllocator());
  StartupData blob{nullptr, 0};
  auto make = [&](SnapshotCreator& creator, const char* source) {
    Isolate* isolate = creator.GetIsolate();
    {
      HandleScope handles(isolate);
      Local<Context> context = Context::New(isolate);
      Context::Scope inside(context);
      Script::Compile(context, String::NewFromUtf8(isolate, source).ToLocalChecked()).ToLocalChecked()->Run(context).ToLocalChecked();
      creator.SetDefaultContext(context);
    }
    return creator.CreateBlob(SnapshotCreator::FunctionCodeHandling::kKeep);
  };
  {
    SnapshotCreator creator(references);
    blob = make(creator, "globalThis.a = 'first'");
  }
  const StartupData first = blob;
  {
    SnapshotCreator creator(Isolate::Allocate(), references, &first);
    blob = make(creator, "globalThis.a += ', second'");
  }
  const StartupData second = blob;
  {
    Isolate::CreateParams params;
    params.array_buffer_allocator = allocator.get(), params.snapshot_blob = &second, params.external_references = references;
    Isolate* isolate = Isolate::Allocate();
    {
      SnapshotCreator creator(isolate, params);
      blob = make(creator, "globalThis.a += ', third'");
    }
    isolate->Dispose();  // unlike the ones before, this creator leaves it to us
  }
  Isolate::CreateParams params;
  params.array_buffer_allocator = allocator.get(), params.snapshot_blob = &blob, params.external_references = references;
  Isolate* isolate = Isolate::New(params);
  {
    Isolate::Scope inside(isolate);
    HandleScope handles(isolate);
    Local<Context> context = Context::New(isolate);
    printf("%s\n", text(isolate, context->Global()->Get(context, String::NewFromUtf8Literal(isolate, "a")).ToLocalChecked()).c_str());
  }
  isolate->Dispose();
  delete[] first.data;
  delete[] second.data;
  delete[] blob.data;
}

struct Clock : platform::tracing::TracingController {
  int64_t ours() { return CurrentTimestampMicroseconds(); }
  int64_t cpu() { return CurrentCpuTimestampMicroseconds(); }
};

void tracing() {
  section("libplatform/v8-tracing.h");
  using namespace platform::tracing;
  auto chunk = std::make_unique<TraceBufferChunk>(3);
  size_t index = 9;
  TraceObject* event = chunk->AddTraceEvent(&index);
  const uint8_t enabled = 1;
  event->InitializeForTesting('X', &enabled, "name", "scope", 1, 2, 0, nullptr, nullptr, nullptr, nullptr, 0, 11, 12, 100, 50, 7, 8);
  event->UpdateDuration(130, 61);
  printf("seq %u, size %zu, index %zu, %c %s %d %d, ts %ld, took %lu %lu\n", chunk->seq(), chunk->size(), index, event->phase(), event->name(), event->pid(), event->tid(), event->ts(), event->duration(), event->cpu_duration());
  while (!chunk->IsFull()) chunk->AddTraceEvent(&index);
  printf("last %zu\n", index);
  chunk->Reset(4);
  printf("seq %u, size %zu\n", chunk->seq(), chunk->size());
  Clock clock;
  printf("clock %d %d\n", clock.ours() > 0, clock.cpu() > 0);
}

struct Global : Object::Wrappable {
  void Trace(cppgc::Visitor* visitor) const override { Wrappable::Trace(visitor); }
};

void wrapped(Platform* platform) {
  section("v8-cppgc.h, v8-object.h, cppgc: scopes by hand");
  std::unique_ptr<ArrayBuffer::Allocator> allocator(ArrayBuffer::Allocator::NewDefaultAllocator());
  Isolate::CreateParams params;
  params.array_buffer_allocator = allocator.get();
  params.cpp_heap = CppHeap::Create(platform, CppHeapCreateParams({})).release();
  Isolate* isolate = Isolate::New(params);
  static bool released = false;
  isolate->SetReleaseCppHeapCallbackForTesting([](std::unique_ptr<CppHeap> heap) { released = heap != nullptr; });
  {
    Isolate::Scope inside(isolate);
    HandleScope handles(isolate);
    Local<Context> context = Context::New(isolate);
    CppHeap* heap = isolate->GetCppHeap();
    auto* global = cppgc::MakeGarbageCollected<Global>(heap->GetAllocationHandle());
    constexpr auto kTag = CppHeapPointerTag::kFirstEmbedderWrappableTag;
    Object::WrapGlobal(isolate, context->Global(), global, kTag);
    printf("wrapped %d, checked %d\n", Object::Unwrap<Global>(isolate, context->Global(), kEmbedderWrappableTagRange) == global, Object::CheckGlobalWrappable(isolate, context->Global(), kEmbedderWrappableTagRange));
    cppgc::HeapHandle& handle = heap->GetHeapHandle();
    using Disallow = cppgc::subtle::DisallowGarbageCollectionScope;
    Disallow::Enter(handle);
    printf("allowed %d", Disallow::IsGarbageCollectionAllowed(handle));
    Disallow::Leave(handle);
    cppgc::subtle::NoGarbageCollectionScope::Enter(handle);
    printf(" %d", Disallow::IsGarbageCollectionAllowed(handle));
    cppgc::subtle::NoGarbageCollectionScope::Leave(handle);
    printf(" %d, old %d\n", Disallow::IsGarbageCollectionAllowed(handle), cppgc::testing::IsHeapObjectOld(global));
    heap->CollectGarbageInYoungGenerationForTesting(cppgc::EmbedderStackState::kNoHeapPointers);
  }
  isolate->Dispose();
  printf("released %d\n", released);
}

void ends() {
  section("v8-initialization.h: how a program ends");
  V8::SetFatalErrorHandler([](const char* file, int line, const char* message) { printf("fatal: %s\n", message), fflush(stdout), _exit(3); });
  inChild("cppgc::internal::Fatal", [] { cppgc::internal::Fatal("a reason"); });
  V8::SetFatalErrorHandler(nullptr);
  V8::SetFatalMemoryErrorCallback([](const char* place, const OOMDetails& details) { printf("no memory: %s, heap %d\n", place, details.is_heap_oom), fflush(stdout), _exit(4); });
  static int data = 5;
  inChild("with a handler for the isolate", [] {
    std::unique_ptr<ArrayBuffer::Allocator> allocator(ArrayBuffer::Allocator::NewDefaultAllocator());
    Isolate::CreateParams params;
    params.array_buffer_allocator = allocator.get();
    params.constraints.set_max_old_generation_size_in_bytes(16 << 20);
    Isolate* isolate = Isolate::New(params);
    Isolate::Scope inside(isolate);
    HandleScope handles(isolate);
    Local<Context> context = Context::New(isolate);
    Context::Scope entered(context);
    isolate->SetOOMErrorHandler([](const char* place, const OOMDetails& details, void* data) { printf("no memory: heap %d, data %d\n", details.is_heap_oom, *static_cast<int*>(data)), fflush(stdout), _exit(*static_cast<int*>(data)); }, &data);
    Script::Compile(context, String::NewFromUtf8Literal(isolate, "const all = []; for (;;) all.push(new Array(1000).fill(all.length))")).ToLocalChecked()->Run(context).IsEmpty();
  });
}

}  // namespace

int main(int argc, char** argv) {
  setvbuf(stdout, nullptr, _IOLBF, 0);
  section("v8-initialization.h");
  V8::SetEntropySource(fillWith);
  V8::SetReturnAddressLocationResolver([](uintptr_t address) { return resolved++, address; });
  printf("icu %d\n", V8::InitializeICU((std::string(argv[0]).substr(0, std::string(argv[0]).rfind('/') + 1) + "icudtl.dat").c_str()));
  V8::InitializeExternalStartupData(argv[0]);
  V8::SetFlagsFromString("--expose-gc --single-threaded");
  std::unique_ptr<Platform> platform = platform::NewSingleThreadedDefaultPlatform();
  V8::InitializePlatform(platform.get());
  V8::Initialize();
  printf("sandbox %d, %zu GB\n", static_cast<int>(V8::GetSandboxMode()), V8::GetSandboxAddressSpace()->size() >> 30);
  {
    World w;
    printf("entropy %d\n", entropy > 0);
    ofIsolate(w);
    ofContext(w);
    others(w);
    w.eval("function deep(n) { return n ? deep(n - 1) + 1 : new Error('e').stack.split('\\n').length; } deep(20)");
    printf("resolved %d\n", resolved > 0);
  }
  snapshots();
  tracing();
  wrapped(platform.get());
  ends();
  V8::Dispose();
  V8::DisposePlatform();
}
