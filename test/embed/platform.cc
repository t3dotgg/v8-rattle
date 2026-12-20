// A program that brings its own platform, as browsers and Node do: v8-platform.h with all classes that an embedder can inherit from, and libplatform/libplatform.h.
#include <sys/mman.h>
#include <unistd.h>

#include <atomic>
#include <chrono>
#include <condition_variable>
#include <deque>
#include <functional>
#include <map>
#include <mutex>
#include <thread>

#include "common.h"
#include "v8-sandbox.h"

using namespace v8;

double seconds() { return std::chrono::duration<double>(std::chrono::steady_clock::now().time_since_epoch()).count(); }

// How often V8 has called what. The numbers depend on time, so only whether it did is printed.
std::map<std::string, std::atomic<int>> calls;
std::mutex calls_mutex;
void called(const char* what) {
  std::lock_guard<std::mutex> lock(calls_mutex);
  calls[what]++;
}

struct Lambda : Task {
  explicit Lambda(std::function<void()> f) : f(std::move(f)) {}
  void Run() override { f(); }
  std::function<void()> f;
};

struct IdleLambda : IdleTask {
  explicit IdleLambda(std::function<void(double)> f) : f(std::move(f)) {}
  void Run(double deadline) override { f(deadline); }
  std::function<void(double)> f;
};

class Runner : public TaskRunner {
 public:
  bool IdleTasksEnabled() override { return true; }
  bool NonNestableTasksEnabled() const override { return true; }
  bool NonNestableDelayedTasksEnabled() const override { return true; }

  bool runOne() {
    std::unique_ptr<Task> task;
    {
      std::lock_guard<std::mutex> lock(mutex_);
      if (tasks_.empty()) return false;
      task = std::move(tasks_.front());
      tasks_.pop_front();
    }
    task->Run();
    return true;
  }
  bool runIdle() {
    std::unique_ptr<IdleTask> task;
    {
      std::lock_guard<std::mutex> lock(mutex_);
      if (idle_.empty()) return false;
      task = std::move(idle_.front());
      idle_.pop_front();
    }
    task->Run(seconds() + 0.01);
    return true;
  }
  void end() {
    std::lock_guard<std::mutex> lock(mutex_);
    tasks_.clear(), idle_.clear();
  }

 protected:
  void PostTaskImpl(std::unique_ptr<Task> task, const SourceLocation& location) override { called(location.Line() ? "PostTask with a line" : "PostTask"), add(std::move(task)); }
  void PostNonNestableTaskImpl(std::unique_ptr<Task> task, const SourceLocation&) override { called("PostNonNestableTask"), add(std::move(task)); }
  void PostDelayedTaskImpl(std::unique_ptr<Task> task, double delay, const SourceLocation&) override { called(delay >= 0 ? "PostDelayedTask" : "wrong delay"), add(std::move(task)); }
  void PostNonNestableDelayedTaskImpl(std::unique_ptr<Task> task, double delay, const SourceLocation&) override { called("PostNonNestableDelayedTask"), add(std::move(task)); }
  void PostIdleTaskImpl(std::unique_ptr<IdleTask> task, const SourceLocation&) override {
    called("PostIdleTask");
    std::lock_guard<std::mutex> lock(mutex_);
    idle_.push_back(std::move(task));
  }

 private:
  void add(std::unique_ptr<Task> task) {
    std::lock_guard<std::mutex> lock(mutex_);
    tasks_.push_back(std::move(task));
  }
  std::mutex mutex_;
  std::deque<std::unique_ptr<Task>> tasks_;
  std::deque<std::unique_ptr<IdleTask>> idle_;
};

class Pages : public PageAllocator {
 public:
  size_t AllocatePageSize() override { return 4096; }
  size_t CommitPageSize() override { return 4096; }
  void SetRandomMmapSeed(int64_t) override { called("SetRandomMmapSeed"); }
  void* GetRandomMmapAddr() override { return nullptr; }
  void* AllocatePages(void* address, size_t length, size_t alignment, Permission permission) override {
    called("AllocatePages");
    const size_t more = length + alignment;
    char* all = static_cast<char*>(mmap(address, more, bits(permission), MAP_PRIVATE | MAP_ANONYMOUS | (permission == kNoAccess ? MAP_NORESERVE : 0), -1, 0));
    if (all == MAP_FAILED) return nullptr;
    char* start = reinterpret_cast<char*>((reinterpret_cast<uintptr_t>(all) + alignment - 1) & ~(alignment - 1));
    if (start != all) munmap(all, start - all);
    if (start + length != all + more) munmap(start + length, all + more - start - length);
    return start;
  }
  bool FreePages(void* address, size_t length) override { return called("FreePages"), !munmap(address, length); }
  bool ReleasePages(void* address, size_t length, size_t new_length) override { return called("ReleasePages"), !munmap(static_cast<char*>(address) + new_length, length - new_length); }
  bool SetPermissions(void* address, size_t length, Permission permission) override { return called("SetPermissions"), !mprotect(address, length, bits(permission)); }
  bool RecommitPages(void* address, size_t length, Permission permission) override { return called("RecommitPages"), !mprotect(address, length, bits(permission)); }
  bool DiscardSystemPages(void* address, size_t size) override { return called("DiscardSystemPages"), !madvise(address, size, MADV_DONTNEED); }
  bool DecommitPages(void* address, size_t size) override { return called("DecommitPages"), mmap(address, size, PROT_NONE, MAP_PRIVATE | MAP_ANONYMOUS | MAP_FIXED | MAP_NORESERVE, -1, 0) == address; }

 private:
  static int bits(Permission permission) {
    switch (permission) {
      case kRead: return PROT_READ;
      case kReadWrite: return PROT_READ | PROT_WRITE;
      case kReadWriteExecute: return PROT_READ | PROT_WRITE | PROT_EXEC;
      case kReadExecute: return PROT_READ | PROT_EXEC;
      default: return PROT_NONE;
    }
  }
};

struct Tracing : TracingController {
  const uint8_t* GetCategoryGroupEnabled(const char* name) override {
    static const uint8_t yes = 1, no = 0;
    return called("GetCategoryGroupEnabled"), strstr(name, "disabled-by-default") ? &no : &yes;
  }
  uint64_t AddTraceEvent(char phase, const uint8_t* flag, const char* name, const char* scope, uint64_t id, uint64_t bind_id, int32_t count, const char** names, const uint8_t* types, const uint64_t* values,
                         std::unique_ptr<ConvertableToTraceFormat>* extras, unsigned flags) override {
    called(*flag && name[0] && count >= 0 && count <= 2 ? "AddTraceEvent" : "wrong event");
    for (int i = 0; i < count; i++)
      if (types[i] == 8) {
        std::string text;
        extras[i]->AppendAsTraceFormat(&text);
        called(text.empty() ? "empty extra" : "an extra of an event");
      }
    return 77;
  }
  uint64_t AddTraceEventWithTimestamp(char, const uint8_t*, const char*, const char*, uint64_t, uint64_t, int32_t, const char**, const uint8_t*, const uint64_t*, std::unique_ptr<ConvertableToTraceFormat>*, unsigned, int64_t) override {
    return called("AddTraceEventWithTimestamp"), 78;
  }
  void UpdateTraceEventDuration(const uint8_t*, const char*, uint64_t handle) override { called(handle == 77 ? "UpdateTraceEventDuration" : "wrong handle"); }
  void AddTraceStateObserver(TraceStateObserver* it) override { called("AddTraceStateObserver"); }
  void RemoveTraceStateObserver(TraceStateObserver* it) override { called("RemoveTraceStateObserver"); }
};

struct Throughput : HighAllocationThroughputObserver {
  void EnterSection() override { called("EnterSection"); }
  void LeaveSection() override { called("LeaveSection"); }
};

struct Blocking : ScopedBlockingCall {
  ~Blocking() override { called("a blocking call has ended"); }
};

void printsStack() { called("a stack trace"); }

class Own : public Platform {
 public:
  Own() {
    for (int i = 0; i < 3; i++) threads_.emplace_back([this] { work(); });
  }
  ~Own() override {
    {
      std::lock_guard<std::mutex> lock(mutex_);
      is_done_ = true;
    }
    has_work_.notify_all();
    for (std::thread& it : threads_) it.join();
  }
  PageAllocator* GetPageAllocator() override { return &pages_; }
  void OnCriticalMemoryPressure() override { called("OnCriticalMemoryPressure"); }
  int NumberOfWorkerThreads() override { return 3; }
  std::shared_ptr<TaskRunner> GetForegroundTaskRunner(Isolate* isolate, TaskPriority priority) override {
    called("GetForegroundTaskRunner");
    std::lock_guard<std::mutex> lock(mutex_);
    auto& runner = runners_[isolate];
    if (!runner) runner = std::make_shared<Runner>();
    return runner;
  }
  bool IdleTasksEnabled(Isolate*) override { return true; }
  std::unique_ptr<ScopedBlockingCall> CreateBlockingScope(BlockingType) override { return called("CreateBlockingScope"), std::make_unique<Blocking>(); }
  double MonotonicallyIncreasingTime() override { return seconds(); }
  double CurrentClockTimeMillis() override { return SystemClockTimeMillis(); }
  StackTracePrinter GetStackTracePrinter() override { return printsStack; }
  TracingController* GetTracingController() override { return &tracing_; }
  void DumpWithoutCrashing() override { called("DumpWithoutCrashing"); }
  HighAllocationThroughputObserver* GetHighAllocationThroughputObserver() override { return &throughput_; }

  void pump(Isolate* isolate) {
    auto runner = std::static_pointer_cast<Runner>(GetForegroundTaskRunner(isolate, TaskPriority::kUserBlocking));
    while (runner->runOne() || runner->runIdle()) {}
  }
  void forget(Isolate* isolate) {
    std::lock_guard<std::mutex> lock(mutex_);
    runners_[isolate]->end();
    runners_.erase(isolate);
  }

 protected:
  std::unique_ptr<JobHandle> CreateJobImpl(TaskPriority priority, std::unique_ptr<JobTask> task, const SourceLocation&) override {
    called("CreateJob");
    return platform::NewDefaultJobHandle(this, priority, std::move(task), NumberOfWorkerThreads());
  }
  void PostTaskOnWorkerThreadImpl(TaskPriority, std::unique_ptr<Task> task, const SourceLocation&) override { called("PostTaskOnWorkerThread"), add(std::move(task)); }
  void PostDelayedTaskOnWorkerThreadImpl(TaskPriority, std::unique_ptr<Task> task, double, const SourceLocation&) override { called("PostDelayedTaskOnWorkerThread"), add(std::move(task)); }

 private:
  void add(std::unique_ptr<Task> task) {
    {
      std::lock_guard<std::mutex> lock(mutex_);
      tasks_.push_back(std::move(task));
    }
    has_work_.notify_one();
  }
  void work() {
    for (;;) {
      std::unique_ptr<Task> task;
      {
        std::unique_lock<std::mutex> lock(mutex_);
        has_work_.wait(lock, [this] { return is_done_ || !tasks_.empty(); });
        if (tasks_.empty()) return;
        task = std::move(tasks_.front());
        tasks_.pop_front();
      }
      task->Run();
    }
  }
  Pages pages_;
  Tracing tracing_;
  Throughput throughput_;
  std::mutex mutex_;
  std::condition_variable has_work_;
  std::deque<std::unique_ptr<Task>> tasks_;
  std::map<Isolate*, std::shared_ptr<Runner>> runners_;
  bool is_done_ = false;
  std::vector<std::thread> threads_;
};

// Its parts are done by all threads of a platform.
class Sum : public JobTask {
 public:
  Sum(int count, std::atomic<int64_t>* sum) : left_(count), sum_(sum) {}
  void Run(JobDelegate* delegate) override {
    ids_ |= 1u << delegate->GetTaskId();
    if (delegate->IsJoiningThread()) is_joining_ = true;
    while (!delegate->ShouldYield()) {
      const int n = left_.fetch_sub(1);
      if (n <= 0) return void(left_ = 0);
      *sum_ += n;
      if (n == 500) delegate->NotifyConcurrencyIncrease();
    }
  }
  size_t GetMaxConcurrency(size_t workers) const override { return std::max(left_.load(), 0) ? 3 : 0; }

 private:
  std::atomic<int> left_;
  std::atomic<unsigned> ids_ = 0;
  std::atomic<bool> is_joining_ = false;
  std::atomic<int64_t>* sum_;
};

void jobs(Platform* platform) {
  std::atomic<int64_t> sum = 0;
  std::unique_ptr<JobHandle> job = platform->PostJob(TaskPriority::kUserVisible, std::make_unique<Sum>(10000, &sum));
  if (job->UpdatePriorityEnabled()) job->UpdatePriority(TaskPriority::kUserBlocking);
  const bool was_valid = job->IsValid();
  job->Join();
  printf("sum %ld, valid %d %d, priority %d\n", static_cast<long>(sum), was_valid, job->IsValid(), job->UpdatePriorityEnabled());
  std::atomic<int64_t> other = 0;
  std::unique_ptr<JobHandle> stopped = platform->CreateJob(TaskPriority::kBestEffort, std::make_unique<Sum>(1000, &other));
  printf("active %d", stopped->IsActive());
  stopped->Cancel();
  printf(" %d, nothing done %d\n", stopped->IsValid(), other.load() == 0);
  std::unique_ptr<JobHandle> detached = platform->PostJob(TaskPriority::kUserBlocking, std::make_unique<Sum>(0, &other));
  detached->CancelAndDetach();
}

void defaults() {
  section("libplatform.h");
  Owner* none = nullptr;
  Isolate* isolate = reinterpret_cast<Isolate*>(&none);  // the default platform only needs its address
  {
    std::unique_ptr<Platform> platform = platform::NewDefaultPlatform(3, platform::IdleTaskSupport::kEnabled, platform::InProcessStackDumping::kEnabled);
    printf("threads %d, idle %d, time %d %d, pages %d\n", platform->NumberOfWorkerThreads(), platform->IdleTasksEnabled(isolate), platform->MonotonicallyIncreasingTime() > 0,
           platform->CurrentClockTimeMillis() > 1e12 && platform->CurrentClockTimeMilliseconds() > 1000000000000 && platform->CurrentClockTimeMillisecondsHighResolution() > 1e12, platform->GetPageAllocator() != nullptr);
    std::shared_ptr<TaskRunner> runner = platform->GetForegroundTaskRunner(isolate);
    std::string order;
    std::atomic<int> workers = 0;
    runner->PostTask(std::make_unique<Lambda>([&] { order += "a"; runner->PostNonNestableTask(std::make_unique<Lambda>([&] { order += "c"; })); }));
    runner->PostTask(std::make_unique<Lambda>([&] { order += "b"; }));
    runner->PostDelayedTask(std::make_unique<Lambda>([&] { order += "d"; }), 0.02);
    if (runner->IdleTasksEnabled()) runner->PostIdleTask(std::make_unique<IdleLambda>([&](double deadline) { order += deadline > platform->MonotonicallyIncreasingTime() ? "i" : "?"; }));
    platform->PostTaskOnWorkerThread(TaskPriority::kUserVisible, std::make_unique<Lambda>([&] { workers++; }));
    platform->PostDelayedTaskOnWorkerThread(TaskPriority::kBestEffort, std::make_unique<Lambda>([&] { workers += 10; }), 0.01);
    platform->PostTaskOnWorkerThread(TaskPriority::kUserBlocking, std::make_unique<Lambda>([&] { workers += 100; runner->PostTask(std::make_unique<Lambda>([&] { workers += 1000; })); }));
    while (workers < 1111 || order.size() < 4) platform::PumpMessageLoop(platform.get(), isolate, platform::MessageLoopBehavior::kWaitForWork);
    platform::RunIdleTasks(platform.get(), isolate, 0.05);
    printf("order %s, workers %d, empty %d\n", order.c_str(), workers.load(), !platform::PumpMessageLoop(platform.get(), isolate));
    jobs(platform.get());
    printf("printer %d, tracing %d\n", platform->GetStackTracePrinter() != nullptr, platform->GetTracingController() != nullptr);
    {
      std::unique_ptr<ScopedBlockingCall> scope = platform->CreateBlockingScope(BlockingType::kWillBlock);
      std::unique_ptr<ScopedBoostablePriority> priority = platform->CreateBoostablePriorityScope();
      printf("scopes %d %d\n", scope != nullptr, priority != nullptr);
      if (priority) priority->BoostPriority(), priority->Reset();
    }
    platform->OnCriticalMemoryPressure(), platform->DumpWithoutCrashing();
    PageAllocator* pages = platform->GetPageAllocator();
    if (pages) {
      const size_t size = pages->AllocatePageSize();
      pages->SetRandomMmapSeed(5);
      void* at = pages->AllocatePages(pages->GetRandomMmapAddr(), 4 * size, 16 * size, PageAllocator::kReadWrite);
      static_cast<char*>(at)[size] = 'x';
      printf("aligned %d, set %d, discarded %d, decommitted %d, recommitted %d, released %d, freed %d\n", reinterpret_cast<uintptr_t>(at) % (16 * size) == 0, pages->SetPermissions(at, size, PageAllocator::kRead),
             pages->DiscardSystemPages(static_cast<char*>(at) + size, size), pages->DecommitPages(static_cast<char*>(at) + size, size), pages->RecommitPages(static_cast<char*>(at) + size, size, PageAllocator::kReadWrite),
             pages->ReleasePages(at, 4 * size, 2 * size), pages->FreePages(at, 2 * size));
      printf("shared %d, grows %d, seals %d\n", pages->CanAllocateSharedPages(), pages->ResizeAllocationAt(at, size, 2 * size, PageAllocator::kReadWrite), pages->SealPages(nullptr, 0));
    }
    platform::NotifyIsolateShutdown(platform.get(), isolate);
  }
  {
    std::unique_ptr<Platform> platform = platform::NewSingleThreadedDefaultPlatform();
    printf("one thread: %d\n", platform->NumberOfWorkerThreads());
    std::atomic<int64_t> sum = 0;
    std::unique_ptr<JobHandle> job = platform->PostJob(TaskPriority::kUserVisible, std::make_unique<Sum>(100, &sum));
    job->Join();
    printf("sum %ld\n", static_cast<long>(sum));
  }
}

int main(int argc, char** argv) {
  setvbuf(stdout, nullptr, _IOLBF, 0);
  SandboxHardwareSupport::InitializeBeforeThreadCreation();
  defaults();

  section("v8-platform.h: a platform of the program");
  V8::InitializeICUDefaultLocation(argv[0]);
  V8::InitializeExternalStartupData(argv[0]);
  V8::SetFlagsFromString("--expose-gc --invocation-count-for-turbofan=50 --allow-natives-syntax");
  {
    Own platform;
    V8::InitializePlatform(&platform);
    V8::Initialize();
    jobs(&platform);
    {
      World w;
      w.eval("let s = 0; function f(o) { return o.a + o.b; } for (let i = 0; i < 3e5; i++) s += f({a: i, b: 1}); s");
      w.run("globalThis.kept = []; for (let i = 0; i < 2e5; i++) kept.push({i, s: 'x' + i}); gc();");
      w.eval("kept.length + kept[199999].s");
      w.run("globalThis.registry = new FinalizationRegistry(held => { globalThis.cleaned = held }); (function() { registry.register({}, 'gone') })()");
      w.run("gc()");
      platform.pump(w.isolate);
      w.eval("globalThis.cleaned");
      w.eval("const wasm = new Uint8Array([0,97,115,109,1,0,0,0,1,7,1,96,2,127,127,1,127,3,2,1,0,7,7,1,3,97,100,100,0,0,10,9,1,7,0,32,0,32,1,106,11]);"
             "WebAssembly.instantiate(wasm).then(r => globalThis.sum = r.instance.exports.add(40, 2)); typeof WebAssembly");
      for (int i = 0; i < 2000 && w.run("globalThis.sum")->IsUndefined(); i++) platform.pump(w.isolate), std::this_thread::sleep_for(std::chrono::milliseconds(1)), w.isolate->PerformMicrotaskCheckpoint();
      w.eval("sum");
      w.eval("function hot(n) { let t = 0; for (let i = 0; i < n; i++) t = (t + i * i) | 0; return t; } for (let i = 0; i < 200; i++) hot(1000); hot(1000)");
      w.isolate->MemoryPressureNotification(MemoryPressureLevel::kCritical);
      w.isolate->LowMemoryNotification();
      platform.pump(w.isolate);
      platform.forget(w.isolate);
    }
    V8::Dispose();
    V8::DisposePlatform();
  }
  for (const char* it : {"GetForegroundTaskRunner", "PostTaskOnWorkerThread", "CreateJob", "AllocatePages", "FreePages", "SetPermissions", "GetCategoryGroupEnabled", "AddTraceEvent", "UpdateTraceEventDuration", "EnterSection", "LeaveSection",
                         "wrong event", "wrong handle", "wrong delay", "empty extra"})
    printf("%s %d\n", it, calls.count(it) && calls[it] > 0);
}
