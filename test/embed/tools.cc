// What a debugger, a profiler and a tracer use: v8-profiler.h, v8-inspector.h, v8-metrics.h, v8-unwinder.h, v8-exception.h's reporter, libplatform/v8-tracing.h.
#include <sys/wait.h>
#include <unistd.h>

#include <algorithm>
#include <atomic>
#include <map>
#include <set>
#include <sstream>

#include "common.h"
#include "inspector/Debugger.h"
#include "inspector/Runtime.h"
#include "inspector/Schema.h"
#include "libplatform/v8-tracing.h"
#include "v8-embedder-state-scope.h"
#include "v8-inspector.h"
#include "v8-metrics.h"
#include "v8-profiler.h"
#include "v8-unwinder.h"

using namespace v8;

Platform* its_platform;

void pump(Isolate* isolate) {
  while (platform::PumpMessageLoop(its_platform, isolate)) {}
}

// ---------------------------------------------------------------------------------------------------------- CpuProfiler

struct Counted : OutputStream {
  WriteResult WriteAsciiChunk(char* data, int size) override {
    text.append(data, size), chunks++;
    return kContinue;
  }
  WriteResult WriteHeapStatsChunk(HeapStatsUpdate* data, int count) override {
    for (int i = 0; i < count; i++) objects += data[i].count;
    return kContinue;
  }
  void EndOfStream() override { ends++; }
  int GetChunkSize() override { return 100; }
  std::string text;
  long chunks = 0, ends = 0, objects = 0;
};

struct Dropped : DiscardedSamplesDelegate {
  explicit Dropped(int* calls) : calls(calls) {}
  void Notify() override { ++*calls; }
  int* calls;
};

const CpuProfileNode* find(const CpuProfileNode* node, const char* name) {
  if (!strcmp(node->GetFunctionNameStr(), name)) return node;
  for (int i = 0; i < node->GetChildrenCount(); i++)
    if (const CpuProfileNode* found = find(node->GetChild(i), name)) return found;
  return nullptr;
}

void nativeWork(const FunctionCallbackInfo<Value>& info) {
  CpuProfiler::CollectSample(info.GetIsolate());
  info.GetReturnValue().Set(1);
}

void* contextOfSample(Isolate* isolate) { return isolate; }

void cpuProfiles() {
  section("v8-profiler.h: CpuProfiler");
  World w;
  w.global("native", Function::New(w.context, nativeWork).ToLocalChecked());
  CpuProfiler::UseDetailedSourcePositionsForProfiling(w.isolate);
  w.run("function outer(n) { let s = 0; for (let i = 0; i < n; i++) s += inner(i); return s; }\n"
        "function inner(x) {\n  if (x % 1000 == 0) native();\n  return Math.sqrt(x) + [x].length; }\n",
        "profiled.js");
  CpuProfiler* profiler = CpuProfiler::New(w.isolate, kDebugNaming, kEagerLogging);
  profiler->SetSamplingInterval(200);
  profiler->SetUsePreciseSampling(false);
  profiler->SetSampleContextExtractor(contextOfSample);
  int dropped = 0;
  CpuProfilingOptions options(kCallerLineNumbers, 10, 100, w.context);
  const CpuProfilingResult few = profiler->Start(std::move(options), std::make_unique<Dropped>(&dropped));
  const CpuProfilingResult all = profiler->Start(w.string("all"), CpuProfilingOptions(kLeafNodeLineNumbers, CpuProfilingOptions::kNoSampleLimit, 200));
  printf("%d %d %d\n", static_cast<int>(few.status), static_cast<int>(all.status), few.id != all.id);
  printf("again %d, title %d\n", static_cast<int>(profiler->StartProfiling(w.string("all"), true)), static_cast<int>(profiler->Start(w.string("more"), kLeafNodeLineNumbers, true, 5).status));
  w.run("let r = 0; const until = Date.now() + 300; while (Date.now() < until) r += outer(5000)");
  CpuProfile* profile = profiler->StopProfiling(w.string("all"));
  CpuProfile* small = profiler->Stop(few.id);
  profiler->StopProfiling(w.string("more"))->Delete();
  pump(w.isolate);
  printf("title %s, enough %d, few %d, dropped %d, in order %d\n", w.text(profile->GetTitle()).c_str(), profile->GetSamplesCount() > 20, small->GetSamplesCount(), dropped > 0,
         profile->GetStartTime() < profile->GetEndTime());
  bool has_time = true, has_js = false, has_context = true;
  for (int i = 0; i < profile->GetSamplesCount(); i++) {
    has_time &= profile->GetSampleTimestamp(i) > 0;
    has_js |= profile->GetSampleState(i) == JS && profile->GetSample(i) != nullptr;
    has_context &= profile->GetSampleContext(i) == nullptr || profile->GetSampleContext(i) == w.isolate;
    if (profile->GetSampleEmbedderState(i) != EmbedderStateTag::EMPTY) has_context = false;
  }
  printf("times %d, some in JS %d, contexts %d\n", has_time, has_js, has_context);
  const CpuProfileNode* root = profile->GetTopDownRoot();
  printf("root %s, parent %d\n", root->GetFunctionNameStr(), root->GetParent() != nullptr);
  for (const char* name : {"outer", "inner", "native"}) {
    const CpuProfileNode* node = find(root, name);
    if (!node) { printf("no %s\n", name); continue; }
    CpuProfileNode::LineTick ticks[64];
    const unsigned lines = node->GetHitLineCount();
    const bool got = lines == 0 || (lines <= 64 && node->GetLineTicks(ticks, 64));
    printf("%s at %s (%s) %d:%d, kind %d, script %d, shared %d, bailout '%s', deopts %d, ids %d %d, lines %d\n", w.text(node->GetFunctionName()).c_str(), w.text(node->GetScriptResourceName()).c_str(),
           node->GetScriptResourceNameStr(), node->GetLineNumber(), node->GetColumnNumber(), node->GetSourceType(), node->GetScriptId() > 0, node->IsScriptSharedCrossOrigin(), node->GetBailoutReason(),
           node->GetDeoptInfos().size() < 5, node->GetNodeId() > 0, node->GetParent() != nullptr, got);
  }
  Counted json;
  profile->Serialize(&json);
  printf("json %d, chunks %d, ends %ld\n", w.run(("typeof (" + json.text + ").nodes").c_str())->IsString(), json.chunks > 5, json.ends);
  profile->Delete(), small->Delete();
  profiler->Dispose();

  // States that only the embedder knows: v8-embedder-state-scope.h says "embedder can define any state after" OTHER, which is 1.
  CpuProfiler* another = CpuProfiler::New(w.isolate);
  another->StartProfiling(w.string("states"), true);
  for (const int state : {1, 2, 200}) {
    EmbedderStateScope scope(w.isolate, w.context, static_cast<EmbedderStateTag>(state));
    w.run("native()");
  }
  CpuProfile* states = another->StopProfiling(w.string("states"));
  std::set<int> seen;
  for (int i = 0; i < states->GetSamplesCount(); i++) seen.insert(static_cast<int>(states->GetSampleEmbedderState(i)));
  printf("states of the embedder:");
  for (const int state : seen) printf(" %d", state);
  printf("\n");
  states->Delete();
  another->Dispose();
}

// --------------------------------------------------------------------------------------------------------- HeapProfiler

struct Progress : ActivityControl {
  ControlOption ReportProgressValue(uint32_t done, uint32_t total) override {
    calls++, is_good &= done <= total;
    return stop_at && calls >= stop_at ? kAbort : kContinue;
  }
  int calls = 0, stop_at = 0;
  bool is_good = true;
};

struct Names : HeapProfiler::ContextNameResolver {
  const char* GetName(Local<Context>) override { return "the only context"; }
};

struct Outside : EmbedderGraph::Node {
  Outside(const char* name, size_t size, Node* wrapper = nullptr, bool is_root = false) : name(name), size(size), wrapper(wrapper), is_root(is_root) {}
  const char* Name() override { return name; }
  size_t SizeInBytes() override { return size; }
  Node* WrapperNode() override { return wrapper; }
  bool IsRootNode() override { return is_root; }
  const char* NamePrefix() override { return is_root ? nullptr : "Prefix"; }
  Detachedness GetDetachedness() override { return Detachedness::kDetached; }
  const char* name;
  size_t size;
  Node* wrapper;
  bool is_root;
};

struct Hold {
  Global<Object> object;
};

void buildGraph(Isolate* isolate, EmbedderGraph* graph, void* data) {
  Local<Object> object = static_cast<Hold*>(data)->object.Get(isolate);
  EmbedderGraph::Node* js = graph->V8Node(object.As<Value>());
  EmbedderGraph::Node* group = graph->AddNode(std::make_unique<Outside>("Group", 0, nullptr, true));
  EmbedderGraph::Node* node = graph->AddNode(std::make_unique<Outside>("Node", 1234));
  graph->AddNode(std::make_unique<Outside>("Wrapped", 77, js));
  graph->AddEdge(group, node, "first"), graph->AddEdge(node, js), graph->AddWeakEdge(js, node, "weak");
  graph->AddNativeSize(1000);
  printf("taking %d, name %s\n", isolate->GetHeapProfiler()->IsTakingSnapshot(), isolate->GetHeapProfiler()->CopyNameForHeapSnapshot("a name"));
}

EmbedderGraph::Node::Detachedness detachedness(Isolate*, const Local<Value>& value, uint16_t class_id, void* data) {
  ++*static_cast<int*>(data);
  return class_id == 3 && value->IsObject() ? EmbedderGraph::Node::Detachedness::kDetached : EmbedderGraph::Node::Detachedness::kUnknown;
}

struct WithField : QueryObjectPredicate {
  explicit WithField(World& w) : w(w) {}
  bool Filter(Local<Object> object) override { return object->HasOwnProperty(w.context, w.string("findMe")).FromMaybe(false); }
  World& w;
};

void heapProfiles() {
  section("v8-profiler.h: HeapProfiler");
  World w;
  HeapProfiler* profiler = w.isolate->GetHeapProfiler();
  Local<Object> made = w.run("class Special { constructor() { this.child = {findMe: 1}; this.text = 'some text'; this.n = 12345.5; this.big = 10n ** 30n; } }; globalThis.kept = new Special()").As<Object>();
  Hold hold{{w.isolate, made}};
  hold.object.SetWrapperClassId(3);
  int calls = 0;
  profiler->AddBuildEmbedderGraphCallback(buildGraph, &hold);
  profiler->SetGetDetachednessCallback(detachedness, &calls);
  Progress progress;
  Names names;
  HeapProfiler::HeapSnapshotOptions options;
  options.control = &progress, options.context_name_resolver = &names, options.numerics_mode = HeapProfiler::NumericsMode::kExposeNumericValues;
  options.stack_state = cppgc::EmbedderStackState::kNoHeapPointers;
  const HeapSnapshot* snapshot = profiler->TakeHeapSnapshot(options);
  printf("progress %d %d, detachedness asked %d, count %d %d, taking %d\n", progress.calls > 1, progress.is_good, calls > 0, profiler->GetSnapshotCount(), profiler->GetHeapSnapshot(0) == snapshot, profiler->IsTakingSnapshot());
  const SnapshotObjectId id = profiler->GetObjectId(made.As<Value>());
  const HeapGraphNode* node = snapshot->GetNodeById(id);
  printf("%s, type %d, size %d, id %d, max %d, native %d\n", w.text(node->GetName()).c_str(), node->GetType(), node->GetShallowSize() > 0, node->GetId() == id, id <= snapshot->GetMaxSnapshotJSObjectId(),
         profiler->GetObjectId(static_cast<NativeObject>(&hold)) == HeapProfiler::kUnknownObjectId);
  std::map<std::string, std::string> edges;
  for (int i = 0; i < node->GetChildrenCount(); i++) {
    const HeapGraphEdge* edge = node->GetChild(i);
    if (edge->GetFromNode() != node) printf("another one\n");
    if (edge->GetType() == HeapGraphEdge::kProperty) edges[w.text(edge->GetName())] = w.text(edge->GetToNode()->GetName()) + " " + std::to_string(edge->GetToNode()->GetType());
    if (edge->GetType() == HeapGraphEdge::kWeak) edges["weak " + w.text(edge->GetName())] = w.text(edge->GetToNode()->GetName());
  }
  for (auto& [name, to] : edges) printf("  .%s = %s\n", name.c_str(), to.c_str());
  std::set<std::string> ours;
  for (int i = 0; i < snapshot->GetNodesCount(); i++) {
    const std::string name = w.text(snapshot->GetNode(i)->GetName());
    if (snapshot->GetNode(i)->GetType() == HeapGraphNode::kNative && (name.find("Node") != std::string::npos || name.find("Group") != std::string::npos || name.find("Wrapped") != std::string::npos))
      ours.insert(name + " " + std::to_string(snapshot->GetNode(i)->GetShallowSize()));
    if (name.find("the only context") != std::string::npos) ours.insert(name);
  }
  for (const std::string& it : ours) printf("  native %s\n", it.c_str());
  printf("root '%s' %d\n", w.text(snapshot->GetRoot()->GetName()).c_str(), snapshot->GetRoot()->GetChildrenCount() > 1);
  Local<Value> found = profiler->FindObjectById(id);
  printf("found %d\n", found == made);
  Counted json;
  json.text.reserve(1 << 22);
  snapshot->Serialize(&json);
  printf("json %s, ends %ld\n", w.run(("Object.keys(JSON.parse(" + w.text(JSON::Stringify(w.context, w.string(json.text.c_str())).ToLocalChecked()) + ")).join()").c_str())->IsString() ? "parses" : "no", json.ends);
  const_cast<HeapSnapshot*>(snapshot)->Delete();
  Progress stopped;
  stopped.stop_at = 2;
  printf("stopped %d\n", profiler->TakeHeapSnapshot(&stopped, &names) == nullptr);
  profiler->RemoveBuildEmbedderGraphCallback(buildGraph, &hold);
  profiler->SetGetDetachednessCallback(nullptr, nullptr);
  profiler->DeleteAllHeapSnapshots();
  printf("snapshots %d\n", profiler->GetSnapshotCount());

  profiler->StartTrackingHeapObjects(true);
  w.run("globalThis.more = []; for (let i = 0; i < 1000; i++) more.push({i})");
  Counted stats;
  int64_t time = -1;
  const SnapshotObjectId last = profiler->GetHeapStats(&stats, &time);
  printf("tracked %d %d %d\n", last > id, stats.objects > 1000, time >= 0);
  profiler->StopTrackingHeapObjects(), profiler->ClearObjectIds();

  std::vector<Global<Object>> objects;
  WithField with_field(w);
  profiler->QueryObjects(w.context, &with_field, &objects);
  printf("queried %zu, detached wrappers %zu\n", objects.size(), profiler->GetDetachedJSWrapperObjects().size());

  profiler->StartSamplingHeapProfiler(1024, 8, HeapProfiler::kSamplingForceGC, contextOfSample);
  profiler->SetSamplingHeapProfilerInterval(256);
  w.run("function allocates() { const all = []; for (let i = 0; i < 20000; i++) all.push({i, s: 'x' + i}); return all; }\nglobalThis.all = allocates()", "sampled.js");
  std::unique_ptr<AllocationProfile> allocations(profiler->GetAllocationProfile());
  std::string where;
  size_t bytes = 0;
  std::vector<AllocationProfile::Node*> nodes{allocations->GetRootNode()};
  while (!nodes.empty()) {
    AllocationProfile::Node* it = nodes.back();
    nodes.pop_back();
    for (AllocationProfile::Node* child : it->children) nodes.push_back(child);
    for (const AllocationProfile::Allocation& a : it->allocations)
      if (w.text(it->name) == "allocates") bytes += a.size * a.count, where = w.text(it->script_name) + ":" + std::to_string(it->line_number) + ":" + std::to_string(it->column_number);
  }
  const std::vector<AllocationProfile::Sample>& samples = allocations->GetSamples();
  printf("allocates at %s, enough %d, samples %d %d, live %d, context %d\n", where.c_str(), bytes > 100000, samples.size() > 100, profiler->GetSamplingHeapProfilerSamples().size() > 100,
         samples.empty() || samples[0].is_live, samples.empty() || samples[0].context == w.isolate || !samples[0].context);
  allocations.reset();
  profiler->StopSamplingHeapProfiler();
}

struct Codes : CodeEventHandler {
  using CodeEventHandler::CodeEventHandler;
  void Handle(CodeEvent* event) override {
    kinds[CodeEvent::GetCodeEventTypeName(event->GetCodeType())]++;
    HandleScope handles(Isolate::GetCurrent());
    String::Utf8Value name(Isolate::GetCurrent(), event->GetFunctionName());
    if (*name && !strcmp(*name, "newOne"))
      printf("newOne: %s, line %d column %d, size %d, address %d, comment %s\n", CodeEvent::GetCodeEventTypeName(event->GetCodeType()), event->GetScriptLine(), event->GetScriptColumn(), event->GetCodeSize() > 0,
             event->GetCodeStartAddress() != 0, event->GetComment() ? event->GetComment() : "none");
    String::Utf8Value script(Isolate::GetCurrent(), event->GetScriptName());
    if (*script) scripts.insert(*script);
  }
  std::map<std::string, int> kinds;
  std::set<std::string> scripts;
};

void codeEvents() {
  section("v8-profiler.h: CodeEventHandler");
  World w;
  {
    Codes codes(w.isolate);
    codes.Enable();
    w.run("function newOne() { return 1 }; newOne()", "codes.js");
    codes.Disable();
    for (auto& [kind, count] : codes.kinds) printf("%s %d\n", kind.c_str(), count > 0);
    printf("from codes.js %zu\n", codes.scripts.count("codes.js"));
  }
}

// ----------------------------------------------------------------------------------------------------------- inspector

using namespace v8_inspector;

StringView view(const char* s) { return StringView(reinterpret_cast<const uint8_t*>(s), strlen(s)); }

std::string plain(StringView s) {
  std::string text;
  for (size_t i = 0; i < s.length(); i++) text += static_cast<char>(s.is8Bit() ? s.characters8()[i] : s.characters16()[i]);
  return text;
}

// Ids of objects and scripts, times and hashes are numbers of the run.
std::string steady(std::string s) {
  for (const char* key : {"\"objectId\":\"", "\"timestamp\":", "\"scriptId\":\"", "\"uniqueId\":\"", "\"debuggerId\":\"", "\"hash\":\"", "\"uniqueContextId\":\"", "\"exceptionId\":", "\"id\":\"", "\"callFrameId\":\"", "\"scriptHash\":\"", "\"isolateId\":\""})
    for (size_t at = 0; (at = s.find(key, at)) != std::string::npos;) {
      at += strlen(key);
      size_t end = at;
      while (end < s.size() && s[end] != '"' && s[end] != ',' && s[end] != '}') end++;
      s.replace(at, end - at, "#");
    }
  return s.size() > 600 ? s.substr(0, 600) + ".." : s;
}

struct Client : V8InspectorClient, V8Inspector::Channel {
  explicit Client(World& w) : w(w) {}
  void sendResponse(int id, std::unique_ptr<StringBuffer> message) override { printf("  -> %d %s\n", id, steady(plain(message->string())).c_str()); }
  void sendNotification(std::unique_ptr<StringBuffer> message) override {
    const std::string text = plain(message->string());
    if (size_t at = text.find("\"callFrameId\":\""); at != std::string::npos) at += 15, frame = text.substr(at, text.find('"', at) - at);
    printf("  -- %s\n", steady(text).c_str());
  }
  void flushProtocolNotifications() override { flushes++; }

  void runMessageLoopOnPause(int group) override {
    printf("  paused in group %d\n", group);
    send("{\"id\": 100, \"method\": \"Debugger.evaluateOnCallFrame\", \"params\": {\"callFrameId\": \"" + frame + "\", \"expression\": \"local * 2\"}}");
    send(++pauses < 3 ? R"x({"id": 101, "method": "Debugger.stepOver"})x" : R"x({"id": 102, "method": "Debugger.resume"})x");
  }
  void quitMessageLoopOnPause() override { quits++; }
  Local<Context> ensureDefaultContextInGroup(int) override { return w.context; }
  void maxAsyncCallStackDepthChanged(int depth) override { printf("  depth %d\n", depth); }
  double currentTimeMS() override { return 1000; }
  int64_t generateUniqueId() override { return ++ids; }
  void consoleAPIMessage(int group, Isolate::MessageErrorLevel level, const StringView& message, const StringView& url, unsigned line, unsigned column, V8StackTrace* trace) override {
    printf("  console: group %d level %d '%s' %s:%u:%u, %zu frames, top %s\n", group, level, plain(message).c_str(), plain(url).c_str(), line, column, trace ? trace->frames().size() : 0, trace ? plain(trace->topFunctionName()).c_str() : "");
  }
  void consoleTime(Isolate* isolate, Local<String> label) override { printf("  time %s\n", w.text(label).c_str()); }
  void consoleTimeEnd(Isolate* isolate, Local<String> label) override { printf("  time end %s\n", w.text(label).c_str()); }
  void consoleClear(int group) override { printf("  clear %d\n", group); }
  std::unique_ptr<StringBuffer> valueSubtype(Local<Value> value) override {
    return value->IsObject() && value.As<Object>()->InternalFieldCount() == 1 ? StringBuffer::create(view("node")) : nullptr;
  }
  std::unique_ptr<StringBuffer> descriptionForValueSubtype(Local<Context>, Local<Value>) override { return StringBuffer::create(view("a node of ours")); }
  MaybeLocal<Value> memoryInfo(Isolate* isolate, Local<Context>) override { return w.string("memory"); }
  bool canExecuteScripts(int) override { return true; }
  std::unique_ptr<StringBuffer> resourceNameToUrl(const StringView& name) override { return StringBuffer::create(view(("url:" + plain(name)).c_str())); }
  void installAdditionalCommandLineAPI(Local<Context> context, Local<Object> api) override { api->Set(context, w.string("$ours"), w.number(77)).Check(); }
  void runIfWaitingForDebugger(int group) override { printf("  goes on in group %d\n", group); }

  void send(const std::string& message) { session->dispatchProtocolMessage(view(message.c_str())); }

  World& w;
  std::unique_ptr<V8InspectorSession> session;
  std::string frame = "0";
  int flushes = 0, quits = 0, pauses = 0;
  int64_t ids = 0;
};

struct Inspected : V8InspectorSession::Inspectable {
  explicit Inspected(World& w) : w(w) {}
  Local<Value> get(Local<Context>) override { return w.string("inspected"); }
  World& w;
};

V8Inspector* its_inspector;

void stores(const FunctionCallbackInfo<Value>&) {
  V8StackTraceId stored = its_inspector->storeCurrentStackTrace(view("outside"));
  V8StackTraceId again(stored.ToString()->string());
  printf("stored %d %d\n", stored.IsInvalid(), again.id == stored.id && again.debugger_id == stored.debugger_id);
  its_inspector->externalAsyncTaskStarted(stored), its_inspector->externalAsyncTaskFinished(stored);
  printf("captured %zu\n", its_inspector->captureStackTrace(true)->frames().size());
}

void inspector() {
  section("v8-inspector.h");
  World w;
  Client client(w);
  std::unique_ptr<V8Inspector> inspector = V8Inspector::create(w.isolate, &client);
  V8ContextInfo info(w.context, 1, view("a context"));
  info.auxData = view("{\"isDefault\":true}"), info.hasMemoryOnConsole = true, info.origin = view("origin");
  inspector->contextCreated(info);
  const int context_id = V8ContextInfo::executionContextId(w.context);
  Local<Context> by_id;
  const V8DebuggerId debugger = inspector->uniqueDebuggerId(context_id);
  printf("context %d %d, debugger %d %d, isolate %d\n", context_id, inspector->contextById(context_id).ToLocal(&by_id) && by_id == w.context, debugger.isValid(), debugger.toString()->string().length() > 3 && debugger.pair().first != 0,
         inspector->isolateId() != 0);
  client.session = inspector->connect(1, &client, view("{}"), V8Inspector::kFullyTrusted);
  printf("can %d %d\n", V8InspectorSession::canDispatchMethod(view("Runtime.evaluate")), V8InspectorSession::canDispatchMethod(view("Page.reload")));
  printf("domains %zu\n", client.session->supportedDomains().size());
  client.send(R"x({"id": 1, "method": "Runtime.enable"})x");
  client.send(R"x({"id": 2, "method": "Debugger.enable"})x");
  client.send(R"x({"id": 3, "method": "Runtime.evaluate", "params": {"expression": "[1, 'two', {three: 3}, $ours]", "generatePreview": true, "includeCommandLineAPI": true}})x");
  client.send(R"x({"id": 4, "method": "Runtime.evaluate", "params": {"expression": "throw new TypeError('bad')"}})x");
  client.send(R"x({"id": 5, "method": "Runtime.evaluate", "params": {"expression": "Promise.resolve(5)", "awaitPromise": true}})x");
  w.isolate->PerformMicrotaskCheckpoint();
  client.send(R"x({"id": 6, "method": "No.such"})x");
  client.send("{broken");
  w.run("function pausesHere() { let local = 21; debugger; return local; }\nconsole.log('from the console', 42); console.time('a'); console.timeEnd('a'); console.clear(); console.error(new Error('e').message)", "inspected.js");
  w.eval("pausesHere()");
  w.eval("typeof console.memory");
  client.session->addInspectedObject(std::make_unique<Inspected>(w));
  client.send(R"x({"id": 7, "method": "Runtime.evaluate", "params": {"expression": "$0", "includeCommandLineAPI": true}})x");
  const V8InspectorSession::EvaluateResult result = client.session->evaluate(w.context, view("1 + 2"), true);
  printf("evaluate %d %s\n", static_cast<int>(result.type), w.text(result.value).c_str());

  std::unique_ptr<protocol::Runtime::API::RemoteObject> remote = client.session->wrapObject(w.context, w.run("({a: 1, b: [2]})"), view("group"), true);
  std::vector<uint8_t> cbor;
  remote->AppendSerialized(&cbor);
  printf("wrapped %d\n", cbor.size() > 20);
  std::unique_ptr<StringBuffer> error, group;
  Local<Value> value;
  Local<Context> in;
  printf("unwrap %d", client.session->unwrapObject(&error, view("{\"nothing\":1}"), &value, &in, &group));
  printf(" %s\n", error ? plain(error->string()).c_str() : "none");
  client.session->releaseObjectGroup(view("group"));
  auto matches = client.session->searchInTextByLines(view("one\ntwo\nthree two"), view("two"), true, false);
  printf("matches %zu\n", matches.size());

  Local<ObjectTemplate> nodes = ObjectTemplate::New(w.isolate);
  nodes->SetInternalFieldCount(1);
  w.global("node", nodes->NewInstance(w.context).ToLocalChecked());
  client.send(R"x({"id": 8, "method": "Runtime.evaluate", "params": {"expression": "node"}})x");

  // Tasks and stack traces that leave the isolate.
  client.send(R"x({"id": 10, "method": "Runtime.setAsyncCallStackDepth", "params": {"maxDepth": 8}})x");
  int task;
  inspector->asyncTaskScheduled(view("a task"), &task, false), inspector->asyncTaskStarted(&task), inspector->asyncTaskFinished(&task), inspector->asyncTaskCanceled(&task);
  printf("outside of any script %d\n", inspector->storeCurrentStackTrace(view("outside")).IsInvalid());
  its_inspector = inspector.get();
  w.global("stores", Function::New(w.context, stores).ToLocalChecked());
  w.run("function keeps() { stores() } keeps()", "stores.js");
  printf("no stack %d\n", !inspector->captureStackTrace(true) || inspector->captureStackTrace(true)->isEmpty());
  Local<Message> message = Exception::CreateMessage(w.isolate, w.run("function thrower() { return new Error('of a stack') }; thrower()", "stack.js"));
  std::unique_ptr<V8StackTrace> trace = inspector->createStackTrace(message->GetStackTrace());
  if (trace) {
    printf("top %s %s:%d:%d opaque %d, script %d\n%s\n", plain(trace->topFunctionName()).c_str(), plain(trace->topSourceURL()).c_str(), trace->topLineNumber(), trace->topColumnNumber(), trace->isTopScriptOpaque(), trace->topScriptId() > 0,
           plain(trace->toString()->string()).c_str());
    for (const V8StackFrame& it : trace->frames()) printf("  %s %s %d %d\n", plain(it.functionName).c_str(), plain(it.sourceURL).c_str(), it.lineNumber, it.columnNumber);
    printf("clone %d, object %d, first url %s\n", trace->clone()->frames().size() == trace->frames().size(), trace->buildInspectorObject(1) != nullptr, plain(trace->firstNonEmptySourceURL()).c_str());
  }
  const unsigned thrown = inspector->exceptionThrown(w.context, view("Uncaught"), w.run("new RangeError('r')"), view("details"), view("where.js"), 3, 4, std::move(trace), 0);
  inspector->exceptionRevoked(w.context, thrown, view("handled"));
  Local<Value> exception = w.run("globalThis.err = new Error('with data')");
  printf("data %d\n", inspector->associateExceptionData(w.context, exception, w.string("key"), w.string("value")));

  client.session->schedulePauseOnNextStatement(view("reason"), view("{\"more\":1}")), client.session->cancelPauseOnNextStatement();
  client.session->setSkipAllPauses(true), client.session->setSkipAllPauses(false);
  printf("state %d, flushes %d, quits %d\n", client.session->state().size() > 5, client.flushes > 0, client.quits);
  inspector->idleStarted(), inspector->idleFinished(), inspector->allAsyncTasksCanceled();
  client.session->stop();
  client.session.reset();
  std::shared_ptr<V8InspectorSession> shared = inspector->connectShared(1, &client, view("{}"), V8Inspector::kUntrusted, V8Inspector::kWaitingForDebugger);
  shared->dispatchProtocolMessage(view(R"x({"id": 9, "method": "Runtime.runIfWaitingForDebugger"})x"));
  shared.reset();
  inspector->contextDestroyed(w.context);
  inspector->resetContextGroup(1);
}

// ------------------------------------------------------------------------------------------------ metrics, unwinder, tracing

struct Recorder : metrics::Recorder {
  void AddMainThreadEvent(const metrics::GarbageCollectionFullCycle& event, ContextId) override { full++, reason |= event.reason; }
  void AddMainThreadEvent(const metrics::GarbageCollectionYoungCycle&, ContextId) override { young++; }
  void AddMainThreadEvent(const metrics::WasmModuleDecoded& event, ContextId id) override { decoded += event.success, context = id; }
  void AddMainThreadEvent(const metrics::WasmModuleCompiled& event, ContextId) override { compiled += event.success; }
  void AddMainThreadEvent(const metrics::WasmModuleInstantiated& event, ContextId) override { instantiated += event.success; }
  void AddThreadSafeEvent(const metrics::WasmModulesPerIsolate& event) override { modules = event.count; }
  void NotifyIsolateDisposal() override { disposals++; }
  std::atomic<int> full = 0, young = 0, decoded = 0, compiled = 0, instantiated = 0, disposals = 0, modules = 0, reason = -1;
  ContextId context;
};

constexpr const char* kAdds =
    "const bytes = new Uint8Array([0,97,115,109,1,0,0,0,1,7,1,96,2,127,127,1,127,3,2,1,0,7,7,1,3,97,100,100,0,0,10,9,1,7,0,32,0,32,1,106,11]);"
    "new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports.add(2, 3)";

void measures() {
  section("v8-metrics.h");
  auto recorder = std::make_shared<Recorder>();
  {
    World w;
    w.isolate->SetMetricsRecorder(recorder);
    metrics::LongTaskStats::Reset(w.isolate);
    w.eval(kAdds);
    w.run("gc(); for (let i = 0; i < 1e5; i++) globalThis.x = {i}; gc({type: 'minor'})");
    const metrics::LongTaskStats stats = metrics::LongTaskStats::Get(w.isolate);
    pump(w.isolate);
    const metrics::Recorder::ContextId id = metrics::Recorder::GetContextId(w.context);
    Local<Context> context;
    printf("full %d, young %d, decoded %d, compiled %d, instantiated %d, stats %d\n", recorder->full > 0, recorder->young > 0, recorder->decoded.load(), recorder->compiled.load(), recorder->instantiated.load(),
           stats.gc_full_atomic_wall_clock_duration_us > 0);
    printf("context %d %d %d\n", id.IsEmpty(), metrics::Recorder::GetContext(w.isolate, id).ToLocal(&context) && context == w.context, id == metrics::Recorder::GetContextId(w.context));
  }
  printf("disposals %d\n", recorder->disposals.load());
}

struct Walk {
  JSEntryStubs stubs;
  std::vector<MemoryRange> pages;
  const void* base;
} walk;

void walks(const FunctionCallbackInfo<Value>& info) {
  // From this frame of C++ up to V8's, whose frames the unwinder knows.
  void** frame = static_cast<void**>(__builtin_frame_address(0));
  int steps = 0;
  for (; steps < 100 && !Unwinder::PCIsInV8(walk.pages.size(), walk.pages.data(), frame[1]); steps++) frame = static_cast<void**>(frame[0]);
  RegisterState state;
  state.pc = frame[1], state.sp = frame + 2, state.fp = frame[0];
  RegisterState copy(state);
  const bool is_done = Unwinder::TryUnwindV8Frames(walk.stubs, walk.pages.size(), walk.pages.data(), &copy, walk.base);
  printf("in V8 after %d frames of C++: %d, unwound %d, out of V8 %d, higher %d\n", steps < 100 ? 1 : 0, steps > 0, is_done, !Unwinder::PCIsInV8(walk.pages.size(), walk.pages.data(), copy.pc), copy.sp > state.sp);
  void* frames[32];
  SampleInfo sample;
  state = RegisterState();
  state.pc = frame[1], state.sp = frame + 2, state.fp = frame[0];
  info.GetIsolate()->GetStackSample(state, frames, 32, &sample);
  printf("sample: %d frames, state %d\n", static_cast<int>(sample.frames_count) > 1, sample.vm_state);
}

void unwinding() {
  section("v8-unwinder.h");
  World w;
  walk.stubs = w.isolate->GetJSEntryStubs();
  walk.pages.resize(Isolate::kMinCodePagesBufferSize);
  const size_t count = w.isolate->CopyCodePages(walk.pages.size(), walk.pages.data());
  walk.pages.resize(std::min(count, walk.pages.size()));
  walk.base = static_cast<char*>(__builtin_frame_address(0)) + 4096;
  printf("pages %d\n", count > 0 && count <= Isolate::kMinCodePagesBufferSize);
  w.global("walks", Function::New(w.context, walks).ToLocalChecked());
  w.run("function a() { walks() } function b() { a() } b()");
}

struct Events : platform::tracing::TraceWriter {
  explicit Events(std::map<std::string, int>* seen) : seen(seen) {}
  void AppendTraceEvent(platform::tracing::TraceObject* it) override { (*seen)[it->name()]++; }
  void Flush() override { (*seen)["flush"]++; }
  std::map<std::string, int>* seen;
};

struct Observer : TracingController::TraceStateObserver {
  void OnTraceEnabled() override { on++; }
  void OnTraceDisabled() override { off++; }
  int on = 0, off = 0;
};

struct Extra : ConvertableToTraceFormat {
  void AppendAsTraceFormat(std::string* out) const override { *out += "{\"extra\":[1,2]}"; }
};

// These numbers stand in no header for embedders; each of them has a copy of src/tracing/trace-event-no-perfetto.h, as Node has.
constexpr char TRACE_EVENT_PHASE_COMPLETE = 'X', TRACE_EVENT_PHASE_INSTANT = 'I';
constexpr uint8_t TRACE_VALUE_TYPE_INT = 3, TRACE_VALUE_TYPE_COPY_STRING = 7, TRACE_VALUE_TYPE_CONVERTABLE = 8;
constexpr unsigned TRACE_EVENT_FLAG_HAS_ID = 2;

void tracing() {
  section("libplatform/v8-tracing.h");
  using namespace platform::tracing;
  std::ostringstream json;
  std::map<std::string, int> seen;
  {
    platform::tracing::TracingController controller;
    controller.Initialize(TraceBuffer::CreateTraceBufferRingBuffer(4, TraceWriter::CreateJSONTraceWriter(json, "ours")));
    Observer observer;
    controller.AddTraceStateObserver(&observer);
    TraceConfig* config = TraceConfig::CreateDefaultTraceConfig();
    config->AddIncludedCategory("mine"), config->SetTraceRecordMode(RECORD_CONTINUOUSLY);
    printf("%zu categories, mine %d, others %d, mode %d\n", config->GetEnabledCategories().size(), config->IsCategoryGroupEnabled("mine"), config->IsCategoryGroupEnabled("others"), config->GetTraceRecordMode());
    controller.StartTracing(config);
    const uint8_t* flag = controller.GetCategoryGroupEnabled("mine");
    printf("enabled %d %d, name %s\n", *flag, *controller.GetCategoryGroupEnabled("others"), platform::tracing::TracingController::GetCategoryGroupName(flag));
    const char* names[] = {"number", "text"};
    const uint8_t types[] = {TRACE_VALUE_TYPE_INT, TRACE_VALUE_TYPE_COPY_STRING};
    const uint64_t values[] = {static_cast<uint64_t>(-5), reinterpret_cast<uint64_t>("a \"text\"")};
    const uint64_t handle = controller.AddTraceEvent(TRACE_EVENT_PHASE_COMPLETE, flag, "event", nullptr, 1, 0, 2, names, types, values, nullptr, TRACE_EVENT_FLAG_HAS_ID);
    controller.UpdateTraceEventDuration(flag, "event", handle);
    std::unique_ptr<ConvertableToTraceFormat> extra[] = {std::make_unique<Extra>()};
    const uint8_t type[] = {TRACE_VALUE_TYPE_CONVERTABLE};
    const uint64_t none[] = {0};
    controller.AddTraceEventWithTimestamp(TRACE_EVENT_PHASE_INSTANT, flag, "with extra", "scope", 0, 0, 1, names, type, none, extra, 0, 1000);
    controller.StopTracing();
    controller.RemoveTraceStateObserver(&observer);
    printf("on %d, off %d\n", observer.on, observer.off);
  }
  std::string text = json.str();
  for (const char* part : {"\"ours\":[", "\"name\":\"event\"", "\"number\":-5", "\"text\":\"a \\\"text\\\"\"", "\"name\":\"with extra\"", "\"ts\":1000", "{\"extra\":[1,2]}"})
    printf("%s %d\n", part, text.find(part) != std::string::npos);
}

// V8's own events, in a platform with a tracing controller of its own.
void traced(const char* program) {
  section("events of V8's own");
  std::map<std::string, int> seen;
  auto controller = std::make_unique<platform::tracing::TracingController>();
  platform::tracing::TracingController* it = controller.get();
  it->Initialize(platform::tracing::TraceBuffer::CreateTraceBufferRingBuffer(platform::tracing::TraceBuffer::kRingBufferChunks, new Events(&seen)));
  V8::InitializeICUDefaultLocation(program), V8::InitializeExternalStartupData(program);
  V8::SetFlagsFromString("--expose-gc --single-threaded-gc");
  std::unique_ptr<Platform> platform = platform::NewDefaultPlatform(1, platform::IdleTaskSupport::kEnabled, platform::InProcessStackDumping::kDisabled, std::move(controller), platform::PriorityMode::kApply);
  V8::InitializePlatform(platform.get()), V8::Initialize();
  its_platform = platform.get();
  auto* config = new platform::tracing::TraceConfig();
  config->AddIncludedCategory("v8"), config->AddIncludedCategory("devtools.timeline");
  it->StartTracing(config);
  {
    World w;
    w.run("gc(); (function named() { return 1 })()", "traced.js");
    printf("in the default platform %d\n", platform->GetTracingController() == it);
    pump(w.isolate);
    platform::RunIdleTasks(platform.get(), w.isolate, 0.01);
    platform::NotifyIsolateShutdown(platform.get(), w.isolate);
  }
  it->StopTracing();
  for (auto& [name, count] : seen) printf("%s %d\n", name.c_str(), count > 0);
  V8::Dispose(), V8::DisposePlatform();
}

int main(int, char** argv) {
  if (const pid_t first = fork()) {  // V8 can be initialized only once in a process
    int status = 0;
    waitpid(first, &status, 0);
    if (!status) traced(argv[0]);
    return status != 0;
  }
  tracing();
  {
    Engine its(argv[0], "--expose-gc --single-threaded-gc --no-lazy-feedback-allocation");
    its_platform = its.platform.get();
    cpuProfiles();
    heapProfiles();
    codeEvents();
    inspector();
    measures();
    unwinding();
  }
  return 0;
}
