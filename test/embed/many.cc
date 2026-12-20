// Some thousand different functions of the program as callbacks: templates, accessors, interceptors, weak references, interrupts, microtasks. A library that kept a
// record for each would run out of them.
#include <utility>

#include "common.h"

using namespace v8;

namespace {

constexpr int kCount = 3000;
int freed = 0;
int64_t interrupted = 0, tasks = 0;

template <int n>
void call(const FunctionCallbackInfo<Value>& info) { info.GetReturnValue().Set(info[0].As<Int32>()->Value() + n); }
template <int n>
void get(Local<Name>, const PropertyCallbackInfo<Value>& info) { info.GetReturnValue().Set(n); }
template <int n>
Intercepted find(Local<Name> name, const PropertyCallbackInfo<Value>& info) {
  if (!name->IsString() || name.As<String>()->Length() != 1) return Intercepted::kNo;
  return info.GetReturnValue().Set(-n), Intercepted::kYes;
}
template <int n>
void gone(const WeakCallbackInfo<Global<Object>>& info) { freed += n % 2 + 1, info.GetParameter()->Reset(); }
template <int n>
void interrupt(Isolate*, void* data) { interrupted += n * *static_cast<int*>(data); }
template <int n>
void task(void* data) { tasks += n * *static_cast<int*>(data); }

template <int n>
void add(World& w, Local<ObjectTemplate> type, std::vector<Global<Object>>& weak) {
  HandleScope scope(w.isolate);
  type->Set(w.isolate, ("f" + std::to_string(n)).c_str(), FunctionTemplate::New(w.isolate, call<n>));
  type->SetNativeDataProperty(w.string(("p" + std::to_string(n)).c_str()), get<n>);
  if constexpr (n % 10 == 0) {
    Local<ObjectTemplate> other = ObjectTemplate::New(w.isolate);
    other->SetHandler(NamedPropertyHandlerConfiguration(find<n>));
    type->Set(w.isolate, ("o" + std::to_string(n)).c_str(), other);
  }
  weak[n].Reset(w.isolate, Object::New(w.isolate));
  weak[n].SetWeak(&weak[n], gone<n>, WeakCallbackType::kParameter);
}

// Clang takes 2048 at once.
constexpr auto kThousand = std::make_integer_sequence<int, 1000>();
template <int from, int... n>
void addAll(World& w, Local<ObjectTemplate> type, std::vector<Global<Object>>& weak, std::integer_sequence<int, n...>) { (add<from + n>(w, type, weak), ...); }
template <int from, int... n>
void askAll(World& w, int* data, std::integer_sequence<int, n...>) { ((w.isolate->RequestInterrupt(interrupt<from + n>, data), w.isolate->EnqueueMicrotask(task<from + n>, data)), ...); }

}  // namespace

int main(int, char** argv) {
  Engine engine(argv[0], "--expose-gc");
  World w;
  std::vector<Global<Object>> weak(kCount);
  Local<ObjectTemplate> type = ObjectTemplate::New(w.isolate);
  addAll<0>(w, type, weak, kThousand), addAll<1000>(w, type, weak, kThousand), addAll<2000>(w, type, weak, kThousand);
  w.global("all", type->NewInstance(w.context).ToLocalChecked());
  w.eval("let sum = 0; for (let i = 0; i < 3000; i++) sum += all['f' + i](1); sum");
  w.eval("sum = 0; for (let i = 0; i < 3000; i++) sum += all['p' + i]; sum");
  w.eval("sum = 0; for (let i = 0; i < 3000; i += 10) sum += all['o' + i].x; sum");
  w.eval("function hot(o, n) { let s = 0; for (let i = 0; i < n; i++) s += o.f7(i) + o.p2999; return s; } for (let i = 0; i < 100; i++) hot(all, 1000); hot(all, 1e5)");
  w.isolate->RequestGarbageCollectionForTesting(Isolate::kFullGarbageCollection, StackState::kNoHeapPointers);
  printf("freed %d\n", freed);
  int data = 3;
  askAll<0>(w, &data, kThousand), askAll<1000>(w, &data, kThousand), askAll<2000>(w, &data, kThousand);
  w.run("for (let i = 0; i < 1000; i++);");
  w.isolate->PerformMicrotaskCheckpoint();
  printf("interrupted %ld, tasks %ld\n", interrupted, tasks);
}
