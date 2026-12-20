// What the program around the library does with its own process: signal handlers of its own, threads with little stack, a fork when V8 already runs. Each scene is a
// process, since V8 can be started only once in one.
#include <pthread.h>
#include <signal.h>
#include <sys/mman.h>
#include <sys/time.h>
#include <sys/wait.h>
#include <ucontext.h>
#include <unistd.h>

#include <algorithm>
#include <atomic>
#include <cstdlib>
#include <functional>

#include "common.h"
#include "v8-unwinder.h"
#include "v8-wasm-trap-handler-posix.h"

using namespace v8;

namespace {

const char* program;

void scene(const char* what, const std::function<void()>& f) {
  section(what);
  fflush(stdout);
  if (pid_t child = fork()) {
    int status = 0;
    waitpid(child, &status, 0);
    printf("%s %d\n", WIFSIGNALED(status) ? "signal" : "exit", WIFSIGNALED(status) ? WTERMSIG(status) : WEXITSTATUS(status));
  } else {
    f();
    fflush(stdout);
    _exit(0);
  }
}

// (module (memory 1) (func (export "load") (param i32) (result i32) (i32.load (local.get 0))))
const char* load =
    "new WebAssembly.Instance(new WebAssembly.Module(new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0, 1, 6, 1, 96, 1, 127, 1, 127, 3, 2, 1, 0, 5, 3, 1, 0, 1, 7, 8, 1, 4,"
    " 108, 111, 97, 100, 0, 0, 10, 9, 1, 7, 0, 32, 0, 40, 2, 0, 11]))).exports.load";

// The program's handler asks V8 first (v8-wasm-trap-handler-posix.h), and takes what isn't V8's. It has to return: with siglongjmp the thread would keep the memory
// protection keys that Linux gives a handler, and V8 couldn't read its own tables any more.
std::atomic<int> of_wasm, of_program;

void onFault(int number, siginfo_t* info, void* context) {
  if (TryHandleWebAssemblyTrapPosix(number, info, context)) {
    of_wasm++;
    return;
  }
  of_program++;
  auto& registers = static_cast<ucontext_t*>(context)->uc_mcontext.gregs;
  registers[REG_RIP] = registers[REG_RAX];
}

void faults() {
  struct sigaction action {};
  action.sa_sigaction = onFault;
  action.sa_flags = SA_SIGINFO | SA_ONSTACK;
  sigaction(SIGSEGV, &action, nullptr);
  printf("enabled %d\n", V8::EnableWebAssemblyTrapHandler(false));
  Engine engine(program);
  World w;
  w.global("load", w.run(load));
  w.eval("load(65532)");
  w.eval("load(65533)");
  w.eval("(() => { let n = 0; for (let i = 0; i < 1000; i++) try { load(1 << 20) } catch { n++ } return n })()");
  asm volatile("lea 1f(%%rip), %%rax\n movl $1, 64\n 1:" ::: "rax", "memory");  // its handler goes on at rax
  w.eval("load(-4)");
  printf("of wasm %d, of the program %d\n", of_wasm.load(), of_program.load());
}

// A profiler in the program: a signal comes at any moment, and its handler reads the JavaScript stack. V8's own handler gives itself the rights for all memory that a
// protection key guards; Isolate::GetStackSample() doesn't, so the program has to.
bool has_keys;
Isolate* sampled;
pthread_t sampled_thread;
std::atomic<int> samples, with_frames;

void onProfile(int, siginfo_t*, void* context) {
  if (!pthread_equal(pthread_self(), sampled_thread)) return;  // V8's threads get the signal, too
  for (int key = 1; has_keys && key < 16; key++) pkey_set(key, 0);
  const auto& registers = static_cast<ucontext_t*>(context)->uc_mcontext.gregs;
  RegisterState state;
  state.pc = reinterpret_cast<void*>(registers[REG_RIP]);
  state.sp = reinterpret_cast<void*>(registers[REG_RSP]);
  state.fp = reinterpret_cast<void*>(registers[REG_RBP]);
  void* frames[64];
  SampleInfo info;
  sampled->GetStackSample(state, frames, 64, &info);
  samples++;
  if (info.frames_count > 0) with_frames++;
}

void profile() {
  if (const int key = pkey_alloc(0, 0); key >= 0) has_keys = pkey_free(key) == 0;
  Engine engine(program, "--expose-gc");
  World w;
  sampled = w.isolate, sampled_thread = pthread_self();
  struct sigaction action {};
  action.sa_sigaction = onProfile;
  action.sa_flags = SA_SIGINFO | SA_RESTART;
  sigaction(SIGPROF, &action, nullptr);
  const itimerval often{{0, 1000}, {0, 1000}}, never{};
  setitimer(ITIMER_PROF, &often, nullptr);
  const char* work =
      "(() => { let n = 0; for (let i = 0; i < 300; i++) { const o = JSON.parse(JSON.stringify(Array.from({length: 1000}, (_, k) => ({k, s: 'k' + k + i}))));"
      " n += o.filter(x => /7$/.test(x.k)).map(x => x.s.length).reduce((a, b) => a + b); n += Function('a', 'return a * ' + i)(2); if (i % 50 == 0) gc(); } return n })()";
  while (with_frames < 50) w.run(work);
  setitimer(ITIMER_PROF, &never, nullptr);
  w.eval(work);
  printf("samples %d\n", samples >= with_frames);
}

// Threads with little stack. V8 takes 984 KB if nobody says something else, so on a thread with 1 MB, as Java's are, 40 KB are left for all that doesn't ask how much
// there is. Each of these scripts runs at every third call on the way back from the deepest one, until it has ended well for 50 times. It has run once before, since
// the compiler takes more than most of them. That there wasn't enough (a RangeError, for regular expressions a SyntaxError) isn't printed: it depends on the size of
// frames.
const char* at_the_edge[] = {
    "new RegExp('(a|b)*c(?=d{2,3})(?<n>.)' + i, 'u').exec('ababcddxyz')",
    "JSON.stringify({a: [1, 2, {b: 'c' + i}], d: new Date(0)}, null, 2)",
    "JSON.parse('{\"a\": [1, 2, {\"b\": \"c' + i + '\"}]}', (k, v) => v)",
    "Function('a', 'class A { #x = a; get x() { return this.#x } } return new A().x + ' + i)(1)",
    "'aXbXc'.replace(/X/g, (m, at) => at + i) + 'aXbXc'.split('X') + 'ab'.localeCompare('aa' + i)",
    "[5, 3, i, 1].sort((a, b) => a - b).toString() + [i, 'b', 'a'].sort()",
    "new Intl.NumberFormat('de', {style: 'currency', currency: 'EUR'}).format(i + 0.5)",
    "new Date(i * 1e9).toLocaleString('en', {timeZone: 'America/New_York', dateStyle: 'full', timeStyle: 'long'})",
    "new Error('here ' + i).stack",
    "Array.from({length: 300}, (_, k) => k + i).flatMap(x => [x, [x]]).flat(2).length",
    "eval('let {a, ...b} = {a: ' + i + ', c: 2, d: `x${i}`}; [...Object.entries(b), a].length')",
    "Reflect.ownKeys(new Proxy({a: 1, ['b' + i]: 2}, {ownKeys: t => Reflect.ownKeys(t)})).length",
    "load(1 << 20)",
    "new WebAssembly.Instance(new WebAssembly.Module(new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0]))).exports",
    "2n ** BigInt(2000 + i) % 1000007n + BigInt('0x' + 'f'.repeat(500)) / 3n",
    "Temporal.ZonedDateTime.from('2024-03-10T01:59[America/New_York]').add({minutes: i + 1}).toString()",
    "('x'.repeat(5000) + i).normalize('NFD').toUpperCase().length",
    "structured(i)",
    "gc()",
};

// Hands a value to V8's serializer and back.
void structured(const FunctionCallbackInfo<Value>& info) {
  Isolate* isolate = info.GetIsolate();
  Local<Context> context = isolate->GetCurrentContext();
  Local<Value> value;
  ValueSerializer writer(isolate);
  writer.WriteHeader();
  const bool written = writer.WriteValue(context, info[0]).FromMaybe(false);
  auto [data, size] = writer.Release();
  if (!written) return free(data);
  ValueDeserializer reader(isolate, data, size);
  if (reader.ReadHeader(context).FromMaybe(false) && reader.ReadValue(context).ToLocal(&value)) info.GetReturnValue().Set(value);
  free(data);
}

struct Stack {
  size_t size, limit;  // limit: how much V8 may have, 0: what it takes by itself
  std::atomic<int> threads_done{0};
};

// DEPTHS=yes: how much stack each script takes, and how far below V8's limit it goes. Not for expected/. What lies below the caller gets a pattern before the script,
// and the lowest byte that has changed says how deep it was.
bool say_depths;
unsigned char* lowest;
long most, below;
uintptr_t v8_limit;

void paint(const FunctionCallbackInfo<Value>&) {
  for (volatile unsigned char *p = lowest, *end = static_cast<unsigned char*>(__builtin_frame_address(0)) - 256; p < end; p++) *p = 0xa5;
}

void measure(const FunctionCallbackInfo<Value>&) {
  volatile unsigned char* p = lowest;
  while (*p == 0xa5) p++;
  most = std::max(most, static_cast<unsigned char*>(__builtin_frame_address(0)) - p);
  below = std::max(below, static_cast<long>(v8_limit - reinterpret_cast<uintptr_t>(p)));
}

void* onStack(void* argument) {
  auto& stack = *static_cast<Stack*>(argument);
  const auto here = reinterpret_cast<uintptr_t>(__builtin_frame_address(0));
  pthread_attr_t attributes;
  void* start = nullptr;
  size_t size = 0;
  pthread_getattr_np(pthread_self(), &attributes);
  pthread_attr_getstack(&attributes, &start, &size);
  pthread_attr_destroy(&attributes);
  lowest = static_cast<unsigned char*>(start);

  World w;
  if (stack.limit) w.isolate->SetStackLimit(here - stack.limit);
  v8_limit = here - (stack.limit ? stack.limit : 984 * 1024);
  w.global("load", w.run(load));
  w.global("structured", Function::New(w.context, structured).ToLocalChecked());
  w.global("paint", Function::New(w.context, paint).ToLocalChecked());
  w.global("measure", Function::New(w.context, measure).ToLocalChecked());
  for (const char* script : at_the_edge) {
    const std::string all = std::string("(() => { const ends = new Set(); let well = 0, n = 0, i = 0; const f = i => ") + script +
                            "; try { f(0) } catch {} (function down() { try { down() } catch {} if (well < 50 && n++ % 3 == 0) { try { " +
                            (say_depths ? "paint(); try { f(i++) } finally { measure() }" : "f(i++)") +
                            "; ends.add('well'); well++ } catch ({name}) { if (name != 'RangeError' && name != 'SyntaxError') { ends.add(name); well++ } } } })();"
                            " try { f(i) } catch (e) { ends.add('later ' + e.name) } return [...ends].sort().join() })()";
    most = 0, below = -1'000'000;
    printf("%.40s: %s", script, w.text(w.run(all.c_str())).c_str());
    if (say_depths) printf(" (%ld bytes, %ld below the limit)", most, below);
    printf("\n");
  }
  stack.threads_done++;
  return nullptr;
}

void stacks() {
  Engine engine(program, "--expose-gc");
  for (auto [size, limit] : {std::pair{1024, 0}, {256, 200}}) {
    printf("-- %d KB\n", size);
    Stack stack{size * 1024ul, limit * 1024ul};
    pthread_attr_t attributes;
    pthread_attr_init(&attributes);
    pthread_attr_setstacksize(&attributes, stack.size);
    pthread_t thread;
    if (int error = pthread_create(&thread, &attributes, onStack, &stack)) printf("no thread: %d\n", error);
    pthread_join(thread, nullptr);
    pthread_attr_destroy(&attributes);
    printf("done %d\n", stack.threads_done.load());
  }
}

// A server that starts V8 once and then forks for each request. V8 may have no threads for that.
void forks() {
  setvbuf(stdout, nullptr, _IOLBF, 0);
  V8::InitializeICUDefaultLocation(program);
  V8::InitializeExternalStartupData(program);
  V8::SetFlagsFromString("--single-threaded --expose-gc");
  auto platform = platform::NewSingleThreadedDefaultPlatform();
  V8::InitializePlatform(platform.get());
  V8::Initialize();
  {
    World w;
    w.run("var made = Array.from({length: 1000}, (_, k) => ({k})), add = (a, b) => a + b; for (let i = 0; i < 1e5; i++) add(i, 1)");
    for (int request = 0; request < 3; request++) {
      fflush(stdout);
      if (pid_t child = fork()) {
        int status = 0;
        waitpid(child, &status, 0);
        printf("request %d: %s %d\n", request, WIFSIGNALED(status) ? "signal" : "exit", WIFSIGNALED(status) ? WTERMSIG(status) : WEXITSTATUS(status));
      } else {
        w.global("request", w.number(request));
        w.eval("gc(); made.reduce((n, o) => add(n, o.k), request)");
        w.eval("let made2 = []; for (let i = 0; i < 3e5; i++) made2.push([i]); made2.length + new Intl.NumberFormat('en').format(request + 1e6)");
        w.global("load", w.run(load));
        w.eval("load(request)");
        w.eval("load(-1)");
        Owner another;
        printf("another isolate %d\n", another.isolate != nullptr);
        fflush(stdout);
        _exit(request + 1);
      }
    }
    w.eval("gc(); made.length");
  }
  V8::Dispose();
  V8::DisposePlatform();
}

}  // namespace

int main(int, char* argv[]) {
  setvbuf(stdout, nullptr, _IOLBF, 0);
  program = argv[0];
  say_depths = getenv("DEPTHS") != nullptr;
  scene("a handler for faults", faults);
  scene("a profiler", profile);
  scene("little stack", stacks);
  scene("fork", forks);
  return 0;
}
