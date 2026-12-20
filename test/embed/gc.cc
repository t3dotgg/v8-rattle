// cppgc, the collector for objects of C++: all headers of include/cppgc with a heap of its own, then v8-cppgc.h and v8-traced-handle.h with one that V8 has.
// Most of it is inline in the headers and relies on how the library lays out pages, headers of objects and barriers.
#include <algorithm>
#include <atomic>
#include <map>
#include <thread>

#include "common.h"
#include "cppgc/allocation.h"
#include "cppgc/cross-thread-persistent.h"
#include "cppgc/custom-space.h"
#include "cppgc/default-platform.h"
#include "cppgc/explicit-management.h"
#include "cppgc/garbage-collected.h"
#include "cppgc/heap-consistency.h"
#include "cppgc/heap-handle.h"
#include "cppgc/heap-state.h"
#include "cppgc/heap-statistics.h"
#include "cppgc/heap.h"
#include "cppgc/liveness-broker.h"
#include "cppgc/member.h"
#include "cppgc/name-provider.h"
#include "cppgc/object-size-trait.h"
#include "cppgc/persistent.h"
#include "cppgc/platform.h"
#include "cppgc/prefinalizer.h"
#include "cppgc/process-heap-statistics.h"
#include "cppgc/sentinel-pointer.h"
#include "cppgc/tagged-member.h"
#include "cppgc/testing.h"
#include "cppgc/trace-trait.h"
#include "cppgc/type-traits.h"
#include "cppgc/visitor.h"
#include "v8-cppgc.h"
#include "v8-embedder-heap.h"
#include "v8-traced-handle.h"

namespace {

using cppgc::MakeGarbageCollected;
using cppgc::Member;
using cppgc::Persistent;
using cppgc::WeakMember;
using cppgc::WeakPersistent;
constexpr auto kPrecise = cppgc::EmbedderStackState::kNoHeapPointers;
constexpr auto kConservative = cppgc::EmbedderStackState::kMayContainHeapPointers;

int ended = 0;  // destructors that have run since `ends` was called
int ends() { return std::exchange(ended, 0); }

struct Rope : cppgc::GarbageCollected<Rope>, cppgc::NameProvider {
  explicit Rope(int n, Rope* next = nullptr) : n(n), next(next) {}
  ~Rope() { ended++; }
  void Trace(cppgc::Visitor* visitor) const { visitor->Trace(next), visitor->Trace(weak); }
  const char* GetHumanReadableName() const override { return "a rope"; }
  int n;
  Member<Rope> next;
  WeakMember<Rope> weak;
};

// A mixin has its own table and stands in the middle of an object.
struct Named : cppgc::GarbageCollectedMixin {
  virtual int id() const = 0;
  void Trace(cppgc::Visitor* visitor) const override { visitor->Trace(friend_of); }
  Member<Named> friend_of;
};
struct Base : cppgc::GarbageCollected<Base> {
  virtual ~Base() { ended++; }
  virtual void Trace(cppgc::Visitor* visitor) const { visitor->Trace(rope); }
  Member<Rope> rope;
  int64_t words[3] = {};
};
struct Both final : Base, Named {
  explicit Both(int n) : n(n) {}
  int id() const override { return n; }
  void Trace(cppgc::Visitor* visitor) const override { Base::Trace(visitor), Named::Trace(visitor); }
  int n;
};

struct Last : cppgc::GarbageCollected<Last> {
  CPPGC_USING_PRE_FINALIZER(Last, says);

 public:
  explicit Last(Rope* rope, std::vector<int>* order) : rope(rope), order(order) {}
  void Trace(cppgc::Visitor* visitor) const { visitor->Trace(rope); }
  void says() { order->push_back(rope->n); }  // its members are still there
  Member<Rope> rope;
  std::vector<int>* order;
};

// Bytes behind the object, as the backing store of a vector.
struct Buffer : cppgc::GarbageCollected<Buffer> {
  void Trace(cppgc::Visitor*) const {}
  char* bytes() { return reinterpret_cast<char*>(this + 1); }
  size_t length = 0;
};

struct Weakly : cppgc::GarbageCollected<Weakly> {
  explicit Weakly(Rope* target) : target(target), other(target) {}
  void Trace(cppgc::Visitor* visitor) const {
    visitor->RegisterWeakCallbackMethod<Weakly, &Weakly::look>(this);
    visitor->RegisterWeakCallback([](const cppgc::LivenessBroker& broker, const void* data) { seen += broker.IsHeapObjectAlive(static_cast<const Weakly*>(data)->other) ? 1 : 100; }, this);
  }
  void look(const cppgc::LivenessBroker& broker) {
    if (!broker.IsHeapObjectAlive(target)) target = nullptr, cleared++;
  }
  WeakMember<Rope> target;
  cppgc::UntracedMember<Rope> other;
  static int cleared, seen;
};
int Weakly::cleared = 0, Weakly::seen = 0;

struct Table : cppgc::GarbageCollected<Table> {
  using Pair = cppgc::EphemeronPair<Rope, Rope>;
  void add(Rope* key, Rope* value) { pairs.push_back(Pair(key, value)); }
  void Trace(cppgc::Visitor* visitor) const {
    for (const Pair& it : pairs) visitor->Trace(it);
    visitor->TraceEphemeron(key, &value);
  }
  int left() const { return static_cast<int>(std::count_if(pairs.begin(), pairs.end(), [](const Pair& it) { return it.key.Get() != nullptr; })); }
  std::vector<Pair> pairs;
  WeakMember<Rope> key;
  Member<Rope> value;
};

struct Many : cppgc::GarbageCollected<Many> {
  void Trace(cppgc::Visitor* visitor) const { visitor->TraceMultiple(all, 8), visitor->TraceMultiple(full, 4), visitor->Trace(tagged), visitor->TraceStrongly(weak), visitor->TraceStrongContainer(container), visitor->Trace(pointer); }
  struct One {};
  struct Two {};
  Member<Rope> all[8];
  cppgc::subtle::UncompressedMember<Rope> full[4];
  cppgc::subtle::TaggedUncompressedMember<Rope, One, Two> tagged{One{}, nullptr};
  WeakMember<Rope> weak;
  Buffer* container = nullptr;
  Member<const Rope> pointer;
};

struct Compact : cppgc::CustomSpace<Compact> {
  static constexpr cppgc::CustomSpaceIndex kSpaceIndex = 0;
  static constexpr bool kSupportsCompaction = true;
};
struct Plain : cppgc::CustomSpace<Plain> {
  static constexpr cppgc::CustomSpaceIndex kSpaceIndex = 1;
};
struct Movable : cppgc::GarbageCollected<Movable> {
  explicit Movable(int n) : n(n) {}
  void Trace(cppgc::Visitor*) const {}
  int n;
  char room[100];
};
struct Holder : cppgc::GarbageCollected<Holder> {
  void Trace(cppgc::Visitor* visitor) const {
    visitor->TraceStrongContainer(movable);
    visitor->RegisterMovableReference(const_cast<const Movable**>(&movable));
  }
  Movable* movable = nullptr;
};
struct InPlain : cppgc::GarbageCollected<InPlain> {
  void Trace(cppgc::Visitor*) const {}
  char room[1000];
};

struct Sampler : cppgc::AllocationSampler {
  size_t GetSampleInterval() const override { return 512; }
  bool OnAllocated(void* address, size_t size) override { return allocated++, true; }
  void OnFreed(void* address) override { freed++; }
  bool OnMove(void* from, void* to, size_t size) override { return moved++, true; }
  int allocated = 0, freed = 0, moved = 0;
};

}  // namespace

namespace cppgc {
template <>
struct SpaceTrait<Movable> {
  using Space = Compact;
};
template <>
struct SpaceTrait<InPlain> {
  using Space = Plain;
};
}  // namespace cppgc

namespace {

// Garbage that no register and no old stack slot of `main` names afterwards.
__attribute__((noinline)) void makesGarbage(cppgc::AllocationHandle& to, int count) {
  for (int i = 0; i < count; i++) MakeGarbageCollected<Rope>(to, i, MakeGarbageCollected<Rope>(to, -i));
}

void collect(cppgc::Heap& heap, cppgc::EmbedderStackState stack = kPrecise) { heap.ForceGarbageCollectionSlow("gc.cc", "test", stack); }

void objects(cppgc::Heap& heap) {
  auto& to = heap.GetAllocationHandle();
  section("garbage-collected.h, allocation.h, member.h, persistent.h");
  makesGarbage(to, 100);
  collect(heap);
  printf("ended %d\n", ends());
  {
    Persistent<Rope> kept = MakeGarbageCollected<Rope>(to, 1, MakeGarbageCollected<Rope>(to, 2));
    kept->weak = kept->next;
    kept->next->weak = MakeGarbageCollected<Rope>(to, 3);
    WeakPersistent<Rope> weak(kept->next.Get()), lost(MakeGarbageCollected<Rope>(to, 4));
    collect(heap);
    printf("ended %d, kept %d %d, weak %d %d, lost %d\n", ends(), kept->n, kept->next->n, kept->weak == kept->next, kept->next->weak.Get() == nullptr, !lost);
    kept->next = nullptr;
    collect(heap);
    printf("ended %d, weak %d %d\n", ends(), kept->weak.Get() == nullptr, !weak);
    Persistent<Rope> other = kept, moved = std::move(kept);
    printf("%d %d %d\n", other == moved, !kept, other->n);
    moved.Clear();
    collect(heap);
    printf("ended %d\n", ends());
    Persistent<const Rope> as_const = other;
    WeakPersistent<Rope> sentinel = cppgc::kSentinelPointer;
    collect(heap);
    printf("%d %d\n", as_const->n, sentinel.Get() == cppgc::kSentinelPointer);
  }
  collect(heap);
  printf("ended %d\n", ends());
  // A long chain, more than fits on the marker's stack, and objects that are larger than a page.
  {
    Persistent<Rope> chain;
    for (int i = 0; i < 100000; i++) chain = MakeGarbageCollected<Rope>(to, i, chain.Get());
    Persistent<Buffer> large = MakeGarbageCollected<Buffer>(to, cppgc::AdditionalBytes(1 << 20));
    memset(large->bytes(), 7, 1 << 20);
    collect(heap);
    long sum = 0;
    for (Rope* it = chain; it; it = it->next) sum += it->n;
    printf("chain %ld, large %d %zu, ended %d\n", sum, large->bytes()[(1 << 20) - 1], cppgc::subtle::ObjectSizeTrait<Buffer>::GetSize(*large) >> 20, ends());
  }
  collect(heap);
  printf("ended %d\n", ends());

  section("a mixin, tables of virtual functions of the program");
  {
    Persistent<Named> mixin = MakeGarbageCollected<Both>(to, 7);
    static_cast<Both*>(mixin.Get())->rope = MakeGarbageCollected<Rope>(to, 8);
    mixin->friend_of = MakeGarbageCollected<Both>(to, 9);
    collect(heap);
    printf("%d %d %d, ended %d\n", mixin->id(), static_cast<Both*>(mixin.Get())->rope->n, mixin->friend_of->id(), ends());
    printf("sizes %zu %zu\n", cppgc::subtle::ObjectSizeTrait<Named>::GetSize(*mixin), cppgc::subtle::ObjectSizeTrait<Base>::GetSize(*static_cast<Both*>(mixin.Get())));
  }
  collect(heap);
  printf("ended %d\n", ends());

  section("prefinalizer.h");
  {
    std::vector<int> order;
    Persistent<Last> last = MakeGarbageCollected<Last>(to, MakeGarbageCollected<Rope>(to, 1), &order);
    MakeGarbageCollected<Last>(to, MakeGarbageCollected<Rope>(to, 2), &order);
    MakeGarbageCollected<Last>(to, MakeGarbageCollected<Rope>(to, 3), &order);
    collect(heap);
    last.Clear();
    collect(heap);
    for (int it : order) printf("last %d\n", it);
    printf("ended %d\n", ends());
  }

  section("visitor.h: ephemerons, callbacks, containers");
  {
    Persistent<Table> table = MakeGarbageCollected<Table>(to);
    Persistent<Rope> key = MakeGarbageCollected<Rope>(to, 1);
    table->key = key, table->value = MakeGarbageCollected<Rope>(to, 10);
    for (int i = 0; i < 10; i++) table->add(i % 2 ? key.Get() : MakeGarbageCollected<Rope>(to, i), MakeGarbageCollected<Rope>(to, 100 + i));
    // One value is the key of the next.
    Rope* link = key;
    for (int i = 0; i < 50; i++) {
      Rope* next = MakeGarbageCollected<Rope>(to, 1000 + i);
      table->add(link, next);
      link = next;
    }
    link = nullptr;
    collect(heap);
    printf("left %d, ended %d, last %d\n", table->left(), ends(), table->pairs.back().value->n);
    key.Clear();
    collect(heap);
    printf("left %d, ended %d, %d\n", table->left(), ends(), table->key.Get() == nullptr);
  }
  {
    Persistent<Rope> target = MakeGarbageCollected<Rope>(to, 1);
    Persistent<Weakly> weakly = MakeGarbageCollected<Weakly>(to, target.Get());
    collect(heap);
    printf("cleared %d, seen %d\n", Weakly::cleared, Weakly::seen);
    target.Clear();
    collect(heap);
    printf("cleared %d, seen %d\n", Weakly::cleared, Weakly::seen);
  }
  {
    Persistent<Many> many = MakeGarbageCollected<Many>(to);
    for (int i = 0; i < 8; i += 3) many->all[i] = MakeGarbageCollected<Rope>(to, i);
    many->full[2] = MakeGarbageCollected<Rope>(to, 20);
    many->tagged.SetAs<Many::Two>(MakeGarbageCollected<Rope>(to, 30));
    many->weak = MakeGarbageCollected<Rope>(to, 40);
    many->container = MakeGarbageCollected<Buffer>(to, cppgc::AdditionalBytes(64));
    memcpy(many->container->bytes(), "container", 10);
    many->pointer = MakeGarbageCollected<Rope>(to, 50);
    ends();
    collect(heap);
    printf("%d %d %d %d %d %d %d %s %d, ended %d\n", many->all[0]->n, many->all[3]->n, many->all[6]->n, many->full[2]->n, many->tagged.Is<Many::Two>(), many->tagged.GetAs<Many::Two>()->n, many->weak->n, many->container->bytes(),
           many->pointer->n, ends());
    std::swap(many->all[0], many->all[3]);
    many->all[6] = nullptr;
    many->pointer = nullptr;
    many->tagged.SetAs<Many::One>(many->all[0]);
    collect(heap);
    printf("%d %d %d %d, ended %d\n", many->all[0]->n, many->all[3]->n, many->pointer == nullptr, many->tagged.TryGetAs<Many::Two>() == nullptr, ends());
  }
  collect(heap);
  printf("ended %d\n", ends());
}

void threads(cppgc::Heap& heap) {
  section("cross-thread-persistent.h");
  auto& to = heap.GetAllocationHandle();
  cppgc::subtle::CrossThreadPersistent<Rope> shared = MakeGarbageCollected<Rope>(to, 5);
  cppgc::subtle::WeakCrossThreadPersistent<Rope> weak = shared, lost = MakeGarbageCollected<Rope>(to, 6);
  collect(heap);
  int seen = 0;
  std::thread([&] {
    cppgc::subtle::CrossThreadPersistent<Rope> mine = weak.Lock();
    seen = mine->n + 10 * !lost.Lock();
    std::vector<cppgc::subtle::CrossThreadPersistent<Rope>> copies(1000, mine);
    seen += static_cast<int>(copies.size());
    shared.Clear();
  }).join();
  printf("seen %d, ended %d\n", seen, ends());
  collect(heap);
  printf("ended %d, %d\n", ends(), !weak);
}

template <class Collect>
void compacts(cppgc::AllocationHandle& to, cppgc::HeapHandle& handle, Collect collect) {
  section("custom-space.h, a space that is compacted");
  std::vector<Persistent<Holder>> holders;
  for (int i = 0; i < 4000; i++) {
    Holder* it = MakeGarbageCollected<Holder>(to);
    it->movable = MakeGarbageCollected<Movable>(to, i);
    if (i % 16 == 0) holders.push_back(it);
    if (i % 100 == 0) MakeGarbageCollected<InPlain>(to);
  }
  std::vector<Movable*> before;
  for (auto& it : holders) before.push_back(it->movable);
  cppgc::testing::StandaloneTestingHeap(handle).ForceCompactionForNextGarbageCollection();
  collect();
  int moved = 0, sum = 0;
  for (size_t i = 0; i < holders.size(); i++) moved += holders[i]->movable != before[i], sum += holders[i]->movable->n;
  printf("%zu holders, sum %d, moved %d\n", holders.size(), sum, moved > 100);
}

void steps(cppgc::Heap& heap) {
  auto& to = heap.GetAllocationHandle();
  cppgc::testing::StandaloneTestingHeap testing(heap.GetHeapHandle());
  section("testing.h, heap-state.h: marking in steps, with barriers of the program");
  using State = cppgc::subtle::HeapState;
  auto& handle = heap.GetHeapHandle();
  Persistent<Rope> root = MakeGarbageCollected<Rope>(to, 0);
  auto state = [&] { printf("marking %d, sweeping %d %d, pause %d\n", State::IsMarking(handle), State::IsSweeping(handle), State::IsSweepingOnOwningThread(handle), State::IsInAtomicPause(handle)); };
  state();
  ends();
  testing.StartGarbageCollection();
  testing.ToggleMainThreadMarking(false);
  state();
  for (int i = 1; i < 1000; i++) {
    root->next = MakeGarbageCollected<Rope>(to, i, root->next.Get());
    if (i % 100 == 0) testing.PerformMarkingStep(kPrecise);
  }
  {
    cppgc::subtle::HeapConsistency::WriteBarrierParams params;
    auto type = cppgc::subtle::HeapConsistency::GetWriteBarrierType(root->next, params);
    printf("barrier %d\n", static_cast<int>(type));
    if (type == cppgc::subtle::HeapConsistency::WriteBarrierType::kMarking) cppgc::subtle::HeapConsistency::DijkstraWriteBarrier(params, root->next.Get());
  }
  testing.ToggleMainThreadMarking(true);
  while (!testing.PerformMarkingStep(kPrecise)) {}
  testing.FinalizeGarbageCollection(kPrecise);
  state();
  int length = 0;
  for (Rope* it = root; it; it = it->next) length++;
  printf("length %d, ended %d, conservative %d\n", length, ends(), State::PreviousGCWasConservative(handle));
  root.Clear();

  section("heap-consistency.h");
  using Disallow = cppgc::subtle::DisallowGarbageCollectionScope;
  {
    cppgc::subtle::NoGarbageCollectionScope none(handle);
    makesGarbage(to, 10);
    collect(heap);
    printf("ended %d, allowed %d\n", ends(), Disallow::IsGarbageCollectionAllowed(handle));
  }
  {
    Disallow none(handle);
    printf("allowed %d\n", Disallow::IsGarbageCollectionAllowed(handle));
  }
  collect(heap);
  printf("ended %d, allowed %d\n", ends(), Disallow::IsGarbageCollectionAllowed(handle));

  section("explicit-management.h, object-size-trait.h");
  Persistent<Buffer> buffer = MakeGarbageCollected<Buffer>(to, cppgc::AdditionalBytes(100));
  auto size = [&] { return cppgc::subtle::ObjectSizeTrait<Buffer>::GetSize(*buffer); };
  const size_t first = size();
  const bool grown = cppgc::subtle::Resize(*buffer, cppgc::AdditionalBytes(200));
  const size_t second = size();
  const bool shrunk = cppgc::subtle::Resize(*buffer, cppgc::AdditionalBytes(20));
  printf("%zu, grown %d %zu, shrunk %d %zu\n", first, grown, second, shrunk, size());
  cppgc::subtle::FreeUnreferencedObject(handle, *MakeGarbageCollected<Rope>(to, 1));
  printf("ended %d\n", ends());

  section("testing.h: the state of the stack");
  {
    Rope* volatile on_stack = MakeGarbageCollected<Rope>(to, 77);
    collect(heap, kConservative);
    printf("on the stack %d, conservative %d\n", on_stack->n, State::PreviousGCWasConservative(handle));
    cppgc::testing::OverrideEmbedderStackStateScope precise(handle, kPrecise);
  }
  ends();
}

void numbers(cppgc::Heap& heap) {
  section("heap-statistics.h, process-heap-statistics.h, name-provider.h");
  auto& to = heap.GetAllocationHandle();
  Persistent<Rope> kept = MakeGarbageCollected<Rope>(to, 1, MakeGarbageCollected<Rope>(to, 2));
  collect(heap);
  printf("process %d %d\n", cppgc::ProcessHeapStatistics::TotalAllocatedObjectSize() > 0, cppgc::ProcessHeapStatistics::TotalAllocatedSpace() >= cppgc::ProcessHeapStatistics::TotalAllocatedObjectSize());
}

// ---------------------------------------------------------------------------------------- with an isolate

constexpr auto kTag = static_cast<v8::CppHeapPointerTag>(static_cast<uint16_t>(v8::CppHeapPointerTag::kFirstEmbedderWrappableTag) + 7);
constexpr auto kOther = static_cast<v8::CppHeapPointerTag>(static_cast<uint16_t>(kTag) + 1);

struct Node final : v8::Object::Wrappable {
  explicit Node(int n) : n(n) {}
  ~Node() override { ended++; }
  const char* GetHumanReadableName() const override { return "Program / Node"; }
  const v8::Object::WrapperTypeInfo* GetWrapperTypeInfo() const override { return &kInfo; }
  void Trace(cppgc::Visitor* visitor) const override {
    visitor->Trace(wrapper), visitor->Trace(next), visitor->Trace(data);
    Wrappable::Trace(visitor);
  }
  static constexpr v8::Object::WrapperTypeInfo kInfo{3};
  int n;
  v8::TracedReference<v8::Object> wrapper;
  v8::TracedReference<v8::Data> data;
  Member<Node> next;
};

struct Roots : v8::EmbedderRootsHandler {
  void ResetRoot(const v8::TracedReference<v8::Value>& handle) override { reset++; }
  bool TryResetRoot(const v8::TracedReference<v8::Value>& handle) override { return false; }
  int reset = 0;
};

struct Receiver : v8::CustomSpaceStatisticsReceiver {
  explicit Receiver(std::map<size_t, size_t>* to) : to(to) {}
  void AllocatedBytes(cppgc::CustomSpaceIndex space, size_t bytes) override { (*to)[space.value] = bytes; }
  std::map<size_t, size_t>* to;
};

std::vector<std::unique_ptr<cppgc::CustomSpaceBase>> customSpaces() {
  std::vector<std::unique_ptr<cppgc::CustomSpaceBase>> all;
  all.push_back(std::make_unique<Compact>());
  all.push_back(std::make_unique<Plain>());
  return all;
}

void ofIsolate(v8::Platform* platform) {
  section("v8-cppgc.h: objects of the program that JavaScript holds, and the other way round");
  Sampler sampler;
  v8::CppHeapCreateParams heap_params(customSpaces());
  heap_params.allocation_sampler = &sampler;
  std::unique_ptr<v8::ArrayBuffer::Allocator> allocator(v8::ArrayBuffer::Allocator::NewDefaultAllocator());
  v8::Isolate::CreateParams params;
  params.array_buffer_allocator = allocator.get();
  params.cpp_heap = v8::CppHeap::Create(platform, heap_params).release();
  v8::Isolate* isolate = v8::Isolate::New(params);
  Roots roots;
  {
    v8::Isolate::Scope inside(isolate);
    v8::HandleScope handles(isolate);
    v8::Local<v8::Context> context = v8::Context::New(isolate);
    v8::Context::Scope entered(context);
    isolate->SetEmbedderRootsHandler(&roots);
    v8::CppHeap* heap = isolate->GetCppHeap();
    auto& to = heap->GetAllocationHandle();
    auto collectAll = [&] { isolate->RequestGarbageCollectionForTesting(v8::Isolate::kFullGarbageCollection, kPrecise); };
    auto name = [&](const char* s) { return v8::String::NewFromUtf8(isolate, s).ToLocalChecked(); };
    v8::Local<v8::FunctionTemplate> type = v8::FunctionTemplate::New(isolate);
    type->SetClassName(name("Node"));
    type->PrototypeTemplate()->SetAccessorProperty(name("n"), v8::FunctionTemplate::New(isolate, [](const v8::FunctionCallbackInfo<v8::Value>& info) {
                                                     auto* node = v8::Object::Unwrap<kTag, Node>(info.GetIsolate(), info.This());
                                                     info.GetReturnValue().Set(node ? node->n : -1);
                                                   }));
    type->PrototypeTemplate()->Set(name("append"), v8::FunctionTemplate::New(isolate, [](const v8::FunctionCallbackInfo<v8::Value>& info) {
                                     auto* a = v8::Object::Unwrap<kTag, Node>(info.GetIsolate(), info.This());
                                     auto* b = v8::Object::Unwrap<Node>(info.GetIsolate(), info[0].As<v8::Object>(), v8::kEmbedderWrappableTagRange);
                                     a->next = b;
                                     info.GetReturnValue().Set(b->wrapper);
                                   }));
    auto make = [&](int n) {
      v8::Local<v8::Object> object = type->InstanceTemplate()->NewInstance(context).ToLocalChecked();
      Node* node = MakeGarbageCollected<Node>(to, n);
      v8::Object::Wrap<kTag>(isolate, object, node);
      node->wrapper.Reset(isolate, object);
      return object;
    };
    auto run = [&](const char* source) {
      v8::HandleScope scope(isolate);
      printf("%s: %s\n", source, text(isolate, v8::Script::Compile(context, name(source)).ToLocalChecked()->Run(context).ToLocalChecked()).c_str());
    };
    {
      v8::HandleScope scope(isolate);
      for (const char* it : {"a", "b", "c"}) context->Global()->Set(context, name(it), make(it[0])).Check();
      printf("other tag %d, other object %d\n", v8::Object::Unwrap<kOther, Node>(isolate, make(1)) == nullptr, v8::Object::Unwrap<kTag, Node>(isolate, v8::Object::New(isolate)) == nullptr);
    }
    run("a.n + b.n + c.n");
    run("a.append(b) === b");
    run("b.append(a) === a; b.mark = 'of b'; b = null; c = null");
    collectAll();
    printf("ended %d\n", ends());  // c, and the one with another tag. a holds b
    {
      v8::HandleScope scope(isolate);
      auto* a = v8::Object::Unwrap<kTag, Node>(isolate, context->Global()->Get(context, name("a")).ToLocalChecked().As<v8::Object>());
      context->Global()->Set(context, name("again"), a->next->wrapper.Get(isolate)).Check();
      a->data.Reset(isolate, v8::Symbol::New(isolate, name("held")));
      printf("data %d, equal %d, class %s\n", a->data.Get(isolate)->IsPrivate(), a->wrapper == context->Global()->Get(context, name("a")).ToLocalChecked().As<v8::Object>(), a->GetHumanReadableName());
    }
    run("again.mark + again.n");
    run("a = again = null");
    collectAll();
    printf("ended %d\n", ends());

    section("v8-traced-handle.h");
    {
      v8::HandleScope scope(isolate);
      Persistent<Node> root = MakeGarbageCollected<Node>(to, 1);
      root->wrapper = v8::TracedReference<v8::Object>(isolate, v8::Object::New(isolate));
      v8::TracedReference<v8::Object> copy = root->wrapper, moved = std::move(copy);
      printf("%d %d %d\n", copy.IsEmpty(), moved == root->wrapper, moved.Get(isolate)->Set(context, name("x"), v8::Integer::New(isolate, 5)).FromJust());
      moved.Reset();
      collectAll();
      printf("%s\n", text(isolate, root->wrapper.Get(isolate)->Get(context, name("x")).ToLocalChecked()).c_str());
      printf("as a value %d\n", root->wrapper.As<v8::Value>().Get(isolate)->IsObject());
    }
    collectAll();
    printf("ended %d\n", ends());

    compacts(to, heap->GetHeapHandle(), collectAll);
    printf("moved %d\n", sampler.moved > 0);

    section("v8-cppgc.h: numbers");
    {
      Persistent<InPlain> plain = MakeGarbageCollected<InPlain>(to);
      Persistent<Holder> holder = MakeGarbageCollected<Holder>(to);
      holder->movable = MakeGarbageCollected<Movable>(to, 1);
      collectAll();
      heap->FinishSweepingForTesting();
      std::map<size_t, size_t> bytes;
      heap->CollectCustomSpaceStatisticsAtLastGC({0, 1}, std::make_unique<Receiver>(&bytes));
      for (auto [space, count] : bytes) printf("space %zu: %zu bytes\n", space, count);
      cppgc::HeapStatistics all = heap->CollectStatistics(cppgc::HeapStatistics::DetailLevel::kDetailed);
      printf("level %d, committed %d, used %d, %zu spaces\n", all.detail_level, all.committed_size_bytes > 0, all.used_size_bytes > 0 && all.used_size_bytes <= all.committed_size_bytes, all.space_stats.size());
      for (const auto& it : all.space_stats) printf("  %s: %zu pages, used %zu, %zu kinds of free blocks\n", it.name.c_str(), it.page_stats.size(), it.used_size_bytes, it.free_list_stats.bucket_size.size());
      const std::string kinds = [&] {
        std::vector<std::string> names = all.type_names;
        std::sort(names.begin(), names.end());
        std::string text;
        for (const std::string& it : names) text += (text.empty() ? "" : ", ") + it;
        return text;
      }();
      printf("types: %s\n", kinds.c_str());
      cppgc::HeapStatistics brief = heap->CollectStatistics(cppgc::HeapStatistics::DetailLevel::kBrief);
      printf("level %d, %zu spaces\n", brief.detail_level, brief.space_stats.size());
    }
    for (int i = 0; i < 20000; i++) MakeGarbageCollected<Node>(to, i);
    heap->SetForceIncrementalSweepingForTesting(true);
    collectAll();
    heap->SetForceIncrementalSweepingForTesting(false);
    heap->FinishSweepingForTesting();
    printf("ended %d, sampled %d, freed %d\n", ends(), sampler.allocated > 100, sampler.freed > 100);

    section("v8-isolate.h: garbage while scripts run");
    run("for (let i = 0; i < 2e5; i++) globalThis.last = {i, list: [i, i + 1]}; last.list[1]");
    {
      v8::HandleScope scope(isolate);
      v8::Local<v8::Object> first;
      for (int i = 0; i < 3000; i++) {
        v8::HandleScope one(isolate);
        v8::Local<v8::Object> it = make(i);
        if (i) it->Set(context, name("before"), context->Global()->Get(context, name("chain")).ToLocalChecked()).Check();
        context->Global()->Set(context, name("chain"), it).Check();
        if (i % 1000 == 999) isolate->RequestGarbageCollectionForTesting(v8::Isolate::kMinorGarbageCollection, kPrecise);
      }
    }
    collectAll();
    run("let sum = 0; for (let it = chain; it; it = it.before) sum += it.n; sum");
    run("chain = null");
    collectAll();
    printf("ended %d\n", ends());
    isolate->SetEmbedderRootsHandler(nullptr);
  }
  isolate->Dispose();
  printf("ended %d\n", ends());

  section("v8-cppgc.h: without an isolate");
  {
    std::unique_ptr<v8::CppHeap> heap = v8::CppHeap::Create(platform, v8::CppHeapCreateParams({}));
    heap->EnableDetachedGarbageCollectionsForTesting();
    makesGarbage(heap->GetAllocationHandle(), 5);
    heap->CollectGarbageForTesting(kPrecise);
    printf("ended %d\n", ends());
    makesGarbage(heap->GetAllocationHandle(), 5);
  }
  printf("ended %d\n", ends());
}

}  // namespace

int main(int argc, char** argv) {
  setvbuf(stdout, nullptr, _IOLBF, 0);
  auto platform = std::make_shared<cppgc::DefaultPlatform>(2);
  printf("initialized %d\n", cppgc::IsInitialized());
  v8::V8::InitializeICUDefaultLocation(argv[0]);
  v8::V8::InitializeExternalStartupData(argv[0]);
  v8::V8::SetFlagsFromString("--expose-gc");
  v8::V8::InitializePlatform(platform->GetV8Platform());
  cppgc::InitializeProcess(platform->GetPageAllocator());
  v8::V8::Initialize();
  printf("initialized %d\n", cppgc::IsInitialized());
  for (auto marking : {cppgc::Heap::MarkingType::kAtomic, cppgc::Heap::MarkingType::kIncrementalAndConcurrent}) {
    Sampler sampler;
    Weakly::cleared = Weakly::seen = 0;
    cppgc::Heap::HeapOptions options = cppgc::Heap::HeapOptions::Default();
    options.custom_spaces = customSpaces();
    options.marking_support = marking;
    if (marking == cppgc::Heap::MarkingType::kAtomic) options.sweeping_support = cppgc::Heap::SweepingType::kAtomic;
    options.resource_constraints.initial_heap_size_bytes = 1 << 24;
    options.allocation_sampler = &sampler;
    std::unique_ptr<cppgc::Heap> heap = cppgc::Heap::Create(platform, std::move(options));
    objects(*heap);
    threads(*heap);
    if (marking != cppgc::Heap::MarkingType::kAtomic) steps(*heap);
    numbers(*heap);
    makesGarbage(heap->GetAllocationHandle(), 3);
    heap.reset();
    printf("ended %d, sampled %d %d\n", ends(), sampler.allocated > 100, sampler.freed > 100);
  }
  ofIsolate(platform->GetV8Platform());
  v8::V8::Dispose();
  cppgc::ShutdownProcess();
  v8::V8::DisposePlatform();
}
