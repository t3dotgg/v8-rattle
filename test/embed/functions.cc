// v8-template.h, v8-function.h, v8-function-callback.h, v8-callbacks.h, v8-fast-api-calls.h, v8-exception.h, v8-message.h, v8-extension.h, v8-debug.h
#include <thread>

#include "common.h"
#include "v8-fast-api-calls.h"

using namespace v8;

namespace {

std::string arguments(const FunctionCallbackInfo<Value>& info) {
  std::string all;
  for (int i = 0; i < info.Length(); i++) all += (i ? "," : "") + text(info.GetIsolate(), info[i]);
  return all;
}

struct Point {
  double x, y;
};
std::vector<std::unique_ptr<Point>> points;  // of all objects
constexpr EmbedderDataTypeTag kPoint = 7;

Point* point(Local<Object> object) { return static_cast<Point*>(object->GetAlignedPointerFromInternalField(0, kPoint)); }

void construct(const FunctionCallbackInfo<Value>& info) {
  Isolate* isolate = info.GetIsolate();
  if (!info.IsConstructCall()) return isolate->ThrowException(Exception::TypeError(String::NewFromUtf8Literal(isolate, "Point needs new"))), void();
  points.emplace_back(new Point{info[0]->NumberValue(isolate->GetCurrentContext()).FromMaybe(0), info[1]->NumberValue(isolate->GetCurrentContext()).FromMaybe(0)});
  info.This()->SetAlignedPointerInInternalField(0, points.back().get(), kPoint);
  info.This()->SetInternalField(1, info.NewTarget());
}
void length(const FunctionCallbackInfo<Value>& info) {
  const Point* p = point(info.This());
  info.GetReturnValue().Set(p->x * p->x + p->y * p->y);
}
void getX(const FunctionCallbackInfo<Value>& info) { info.GetReturnValue().Set(point(info.This())->x); }
void setX(const FunctionCallbackInfo<Value>& info) { point(info.This())->x = info[0].As<Number>()->Value(); }
void getY(Local<Name>, const PropertyCallbackInfo<Value>& info) { info.GetReturnValue().Set(point(info.Holder())->y); }
void setY(Local<Name>, Local<Value> value, const PropertyCallbackInfo<Boolean>& info) { point(info.Holder())->y = value.As<Number>()->Value(); }

void templates(World& w) {
  section("v8-template.h, v8-function-callback.h");
  Isolate* isolate = w.isolate;
  Local<FunctionTemplate> base = FunctionTemplate::New(isolate), t = FunctionTemplate::New(isolate, construct, w.string("data"), Local<Signature>(), 2);
  base->SetClassName(w.string("Shape"));
  base->PrototypeTemplate()->Set(isolate, "kind", w.string("shape"));
  t->SetClassName(w.string("Point")), t->SetInterfaceName(w.string("PointInterface")), t->Inherit(base), t->ReadOnlyPrototype();
  Local<Signature> own = Signature::New(isolate, t);
  t->InstanceTemplate()->SetInternalFieldCount(2);
  t->PrototypeTemplate()->Set(isolate, "length2", FunctionTemplate::New(isolate, length, Local<Value>(), own));
  t->PrototypeTemplate()->SetAccessorProperty(w.string("x"), FunctionTemplate::New(isolate, getX, Local<Value>(), own), FunctionTemplate::New(isolate, setX, Local<Value>(), own), DontDelete);
  t->InstanceTemplate()->SetNativeDataProperty(w.string("y"), getY, setY);
  t->Set(w.string("constant"), w.number(12), static_cast<PropertyAttribute>(ReadOnly | DontDelete));
  t->PrototypeTemplate()->SetIntrinsicDataProperty(w.string("each"), kArrayProto_forEach);
  Local<Function> f = t->GetFunction(w.context).ToLocalChecked();
  w.global("Point", f), w.global("Shape", base->GetFunction(w.context).ToLocalChecked());
  w.eval("p = new Point(3, 4); [p.x, p.y, p.length2(), p.kind, p instanceof Shape, p instanceof Point, Point.length, Point.name, Point.constant, String(p)].join(' ')");
  w.eval("p.x = 6; p.y = 8; class Sub extends Point { twice() { return this.length2() * 2; } }; s = new Sub(1, 2); [p.length2(), s.twice(), p.each === Array.prototype.forEach].join(' ')");
  w.eval("Point(1)");
  w.eval("Point.prototype.length2.call({})");
  Local<Object> p = w.run("p").As<Object>(), s = w.run("s").As<Object>();
  printf("%d %d %d, fields %d, %d %d, leaf %d\n", t->HasInstance(p), t->HasInstance(s), t->HasInstance(w.run("({})")), p->InternalFieldCount(), p->GetInternalField(1).As<Value>()->StrictEquals(f), s->GetInternalField(1).As<Value>()->StrictEquals(f), t->IsLeafTemplateForApiObject(p));
  printf("%d %s\n", s->FindInstanceInPrototypeChain(base)->StrictEquals(s), w.text(f->NewInstance(w.context, 0, nullptr).ToLocalChecked()->GetConstructorName()).c_str());
  Local<ObjectTemplate> callable = ObjectTemplate::New(isolate);
  callable->SetCallAsFunctionHandler([](const FunctionCallbackInfo<Value>& info) { info.GetReturnValue().Set(info.IsConstructCall() ? 1000 + info.Length() : info.Length()); });
  callable->MarkAsUndetectable(), callable->SetImmutableProto(), callable->SetCodeLike();
  w.global("callable", callable->NewInstance(w.context).ToLocalChecked());
  w.eval("[callable(1, 2), typeof callable, callable == null].join(' ')");
  printf("immutable %d, code like %d, %d\n", callable->IsImmutableProto(), callable->IsCodeLike(), w.run("callable").As<Object>()->IsCodeLike(isolate));
  const std::string_view names[] = {"first", "second"};
  Local<DictionaryTemplate> dictionary = DictionaryTemplate::New(isolate, names);
  MaybeLocal<Value> its[] = {w.number(1), MaybeLocal<Value>()}, both[] = {w.number(3), w.number(4)};
  printf("%s", w.text(JSON::Stringify(w.context, dictionary->NewInstance(w.context, its)).ToLocalChecked()).c_str());
  printf(" %s\n", w.text(JSON::Stringify(w.context, dictionary->NewInstance(w.context, both)).ToLocalChecked()).c_str());
}

// What an interceptor was asked, one line.
std::string asked;
template <class T>
void note(const char* what, const std::string& name, const PropertyCallbackInfo<T>& info) { asked += std::string(what) + " " + name + (info.ShouldThrowOnError() ? "!; " : "; "); }

struct Named {
  static Intercepted get(Local<Name> name, const PropertyCallbackInfo<Value>& info) {
    const std::string s = text(info.GetIsolate(), name);
    note("get", s, info);
    if (s[0] != 'i') return Intercepted::kNo;
    info.GetReturnValue().Set(name);
    return Intercepted::kYes;
  }
  static Intercepted set(Local<Name> name, Local<Value> value, const PropertyCallbackInfo<Boolean>& info) {
    note("set", text(info.GetIsolate(), name) + "=" + text(info.GetIsolate(), value) + (info.ShouldThrowOnError() ? "!" : ""), info);
    return text(info.GetIsolate(), name)[0] == 'i' ? Intercepted::kYes : Intercepted::kNo;
  }
  static Intercepted query(Local<Name> name, const PropertyCallbackInfo<Integer>& info) {
    note("query", text(info.GetIsolate(), name), info);
    if (text(info.GetIsolate(), name)[0] != 'i') return Intercepted::kNo;
    info.GetReturnValue().Set(ReadOnly);
    return Intercepted::kYes;
  }
  static Intercepted remove(Local<Name> name, const PropertyCallbackInfo<Boolean>& info) {
    note("delete", text(info.GetIsolate(), name), info);
    if (text(info.GetIsolate(), name)[0] != 'i') return Intercepted::kNo;
    info.GetReturnValue().Set(false);
    return Intercepted::kYes;
  }
  static void names(const PropertyCallbackInfo<Array>& info) {
    Local<Value> all[] = {String::NewFromUtf8Literal(info.GetIsolate(), "i1"), String::NewFromUtf8Literal(info.GetIsolate(), "i2")};
    info.GetReturnValue().Set(Array::New(info.GetIsolate(), all, 2));
  }
  static Intercepted define(Local<Name> name, const PropertyDescriptor& d, const PropertyCallbackInfo<Boolean>& info) {
    note("define", text(info.GetIsolate(), name) + (d.has_value() ? ":" + text(info.GetIsolate(), d.value()) : "") + (d.has_get() ? " with get" : ""), info);
    return Intercepted::kNo;
  }
  static Intercepted describe(Local<Name> name, const PropertyCallbackInfo<Value>& info) {
    note("describe", text(info.GetIsolate(), name), info);
    return Intercepted::kNo;
  }
};
struct Indexed {
  static Intercepted get(uint32_t i, const PropertyCallbackInfo<Value>& info) {
    note("get", std::to_string(i), info);
    if (i > 9) return Intercepted::kNo;
    info.GetReturnValue().Set(i * i);
    return Intercepted::kYes;
  }
  static Intercepted set(uint32_t i, Local<Value> value, const PropertyCallbackInfo<Boolean>& info) { return note("set", std::to_string(i) + "=" + text(info.GetIsolate(), value), info), i > 9 ? Intercepted::kNo : Intercepted::kYes; }
  static Intercepted query(uint32_t i, const PropertyCallbackInfo<Integer>& info) {
    note("query", std::to_string(i), info);
    if (i > 9) return Intercepted::kNo;
    info.GetReturnValue().Set(None);
    return Intercepted::kYes;
  }
  static Intercepted remove(uint32_t i, const PropertyCallbackInfo<Boolean>& info) { return note("delete", std::to_string(i), info), info.GetReturnValue().Set(true), i > 9 ? Intercepted::kNo : Intercepted::kYes; }
  static void indices(const PropertyCallbackInfo<Array>& info) {
    Local<Value> all[] = {Integer::New(info.GetIsolate(), 0), Integer::New(info.GetIsolate(), 5)};
    info.GetReturnValue().Set(Array::New(info.GetIsolate(), all, 2));
  }
  static Intercepted define(uint32_t i, const PropertyDescriptor& d, const PropertyCallbackInfo<Boolean>& info) { return note("define", std::to_string(i) + (d.has_enumerable() ? " enumerable" : ""), info), Intercepted::kNo; }
};

void interceptors(World& w) {
  section("v8-callbacks.h: interceptors");
  Local<ObjectTemplate> t = ObjectTemplate::New(w.isolate), described = ObjectTemplate::New(w.isolate), masked = ObjectTemplate::New(w.isolate);
  t->SetHandler(NamedPropertyHandlerConfiguration(Named::get, Named::set, Named::query, Named::remove, Named::names, Named::define, nullptr, w.string("data"), PropertyHandlerFlags::kOnlyInterceptStrings));
  t->SetHandler(IndexedPropertyHandlerConfiguration(Indexed::get, Indexed::set, Indexed::query, Indexed::remove, Indexed::indices, Indexed::define, nullptr));
  described->SetHandler(NamedPropertyHandlerConfiguration(Named::get, Named::set, Named::describe, Named::remove, Named::names, Named::define));
  masked->Set(w.isolate, "inside", w.number(1)), masked->SetHandler(NamedPropertyHandlerConfiguration(Named::get, nullptr, nullptr, nullptr, nullptr, Local<Value>(), PropertyHandlerFlags::kNonMasking));
  w.global("t", t->NewInstance(w.context).ToLocalChecked()), w.global("d", described->NewInstance(w.context).ToLocalChecked()), w.global("m", masked->NewInstance(w.context).ToLocalChecked());
  for (const char* it : {"t.in + t.out", "t.ix = 1; t.ox = 2; t.ox", "'use strict'; t.iy = 1", "'in' in t", "'on' in t", "delete t.in", "delete t.ox", "Object.keys(t)", "t[3] + ',' + t[30]", "t[4] = 5", "t[40] = 5; t[40]", "4 in t", "delete t[4]", "Object.defineProperty(t, 'ov', {value: 7, enumerable: true}).ov",
                         "Object.defineProperty(t, 50, {get() { return 8 }, enumerable: false})[50]", "JSON.stringify(Object.getOwnPropertyDescriptor(t, 'in'))", "JSON.stringify(Object.getOwnPropertyDescriptor(d, 'on'))", "t[Symbol.iterator]", "m.inside + m.ink", "for (var all = [], k in t) all.push(k); all",
                         "function loop(o) { var s = 0; for (var i = 0; i < 2000; i++) s += o[i % 9]; return s; } loop(t)"}) {
    asked.clear();
    w.eval(it);
    printf("   %s\n", asked.size() < 400 ? asked.c_str() : ("asked " + std::to_string(asked.size())).c_str());
  }
  printf("%d %d\n", w.run("t").As<Object>()->HasNamedLookupInterceptor(), w.run("m").As<Object>()->HasIndexedLookupInterceptor());
}

void functions(World& w) {
  section("v8-function.h, v8-function-callback.h: results");
  Isolate* isolate = w.isolate;
  static int which;
  const FunctionCallback give = [](const FunctionCallbackInfo<Value>& info) {
    ReturnValue<Value> r = info.GetReturnValue();
    switch (info[0].As<Int32>()->Value()) {
      case 0: return r.Set(true);
      case 1: return r.Set(1.25);
      case 2: return r.Set(-3);
      case 3: return r.Set(4000000000u);
      case 4: return r.Set(int64_t{1} << 40);
      case 5: return r.SetNull();
      case 6: return r.SetUndefined();
      case 7: return r.SetEmptyString();
      case 8: return r.SetFalse();
      case 9: return r.Set(info.This());
      case 10: return r.Set(Global<Value>(info.GetIsolate(), info[1]));
      case 11: return r.Set(info.DataV2().As<Value>());
      case 12: return r.Set(~uint64_t{0} >> 20);
      default: which = r.Get()->IsUndefined();
    }
  };
  Local<Function> f = Function::New(w.context, give, w.string("the data"), 1).ToLocalChecked();
  f->SetName(w.string("give"));
  w.global("give", f);
  w.eval("Array.from({length: 14}, (_, i) => String(give.call('me', i, 'again'))).join()");
  Local<Value> args[] = {w.number(1), w.number(2)};
  Local<Function> js = w.run("(function outer() { return {method: function(a, b) { return [this.k, a, b].join() }} })().method\n", "place.js").As<Function>(), bound = w.run("(function original() {}).bind({}, 1)").As<Function>();
  printf("%s %s | %s | %s %d %d %s | %d\n", w.text(f->GetName()).c_str(), w.text(js->GetInferredName()).c_str(), w.text(js->GetDebugName()).c_str(), w.text(js->GetScriptOrigin().ResourceName()).c_str(), js->GetScriptLineNumber(), js->GetScriptColumnNumber(),
         w.text(bound->GetBoundFunction().As<Function>()->GetName()).c_str(), js->GetBoundFunction()->IsUndefined());
  printf("%s, %s, id %d\n", w.text(js->Call(isolate, w.context, w.run("({k: 'k'})"), 2, args)).c_str(), w.text(w.run("(class { constructor(a) { this.a = a } })").As<Function>()->NewInstance(w.context, 1, args).ToLocalChecked()->Get(w.context, w.string("a"))).c_str(), js->ScriptId() > 0);
  printf("%d %s, %d\n", which, w.text(js->FunctionProtoToString(w.context)).c_str(), Function::kLineOffsetNotFound);
}

int fast_calls, slow_calls;
void slow(const FunctionCallbackInfo<Value>& info) {
  slow_calls++;
  double sum = 0;
  for (int i = 0; i < info.Length(); i++) sum += info[i]->IsNumber() ? info[i].As<Number>()->Value() : info[i]->IsBigInt() ? static_cast<double>(info[i].As<BigInt>()->Int64Value()) : info[i]->IsString() ? info[i].As<String>()->Length() : 0.5;
  info.GetReturnValue().Set(sum);
}
struct Fast {
  static double ints(Local<Object>, int32_t a, uint32_t b, bool c) { return fast_calls++, a + static_cast<double>(b) + (c ? 0.5 : 0); }
  static double floats(Local<Object>, float a, double b, double c, double d, double e, double f, double g, double h, double i, int32_t j) { return fast_calls++, a + b + c + d + e + f + g + h + i + j; }
  static double longs(Local<Object>, int64_t a, uint64_t b) { return fast_calls++, static_cast<double>(a) + static_cast<double>(b); }
  static double string(Local<Object>, const FastOneByteString& s, int32_t more) { return fast_calls++, s.length + more + (s.data[0] == 'a' ? 0 : 1000); }
  static double value(Local<Object>, Local<Value> it, FastApiCallbackOptions& options) {
    fast_calls++;
    HandleScope scope(options.isolate);
    return it->IsObject() ? it.As<Object>()->Get(options.isolate->GetCurrentContext(), String::NewFromUtf8Literal(options.isolate, "n")).ToLocalChecked().As<Number>()->Value() + options.DataV2().As<Number>()->Value() : -1;
  }
  static void nothing(Local<Object>) { fast_calls++; }
  static bool two(Local<Object>, double a, double b) { return fast_calls++, a < b; }
};

void fast(World& w) {
  section("v8-fast-api-calls.h");
  Local<ObjectTemplate> t = ObjectTemplate::New(w.isolate);
  const CFunction all[] = {CFunction::Make(Fast::ints), CFunction::Make(Fast::floats), CFunction::Make(Fast::longs), CFunction::Make(Fast::string), CFunction::Make(Fast::value), CFunction::Make(Fast::nothing), CFunction::Make(Fast::two)};
  const char* names[] = {"ints", "floats", "longs", "string", "value", "nothing", "two"};
  for (int i = 0; i < 7; i++) t->Set(w.isolate, names[i], FunctionTemplate::New(w.isolate, slow, w.number(100), Local<Signature>(), 1, ConstructorBehavior::kThrow, SideEffectType::kHasSideEffect, &all[i]));
  w.global("fast", t->NewInstance(w.context).ToLocalChecked());
  printf("%u arguments, returns %d, %d\n", all[1].ArgumentCount(), static_cast<int>(all[1].ReturnInfo().GetType()), static_cast<int>(all[1].ArgumentInfo(1).GetType()));
  for (const char* it : {"fast.ints(i, 4000000000, i > 1)", "fast.floats(0.5, 1, 2, 3, 4, 5, 6, 7, 8.25, i)", "fast.longs(i, 7)", "fast.string('a' + 'bc', i)", "fast.value({n: i})", "fast.nothing()", "fast.two(i, 2.5)", "fast.ints('no', i, 1)"}) {
    fast_calls = slow_calls = 0;
    const std::string source = std::string("(() => { function f(i) { 'use strict'; return ") + it + "; } %PrepareFunctionForOptimization(f); const a = [f(1), f(2)]; %OptimizeFunctionOnNextCall(f); a.push(f(3), f(4)); return a.join(); })()";
    printf("%s: %s, fast %d slow %d\n", it, w.text(w.run(source.c_str())).c_str(), fast_calls, slow_calls);
  }
}

void exceptions(World& w) {
  section("v8-exception.h, v8-message.h, v8-debug.h");
  Isolate* isolate = w.isolate;
  using Make = Local<Value> (*)(Local<String>, Local<Value>);
  for (Make make : {Make(Exception::RangeError), Make(Exception::ReferenceError), Make(Exception::SyntaxError), Make(Exception::TypeError), Make(Exception::WasmCompileError), Make(Exception::WasmLinkError), Make(Exception::WasmRuntimeError), Make(Exception::WasmSuspendError), Make(Exception::Error)}) {
    Local<Object> options = Object::New(isolate);
    options->Set(w.context, w.string("cause"), w.string("because")).Check();
    Local<Value> e = make(w.string("message"), options);
    printf("%s (%s) ", w.text(e).c_str(), w.text(e.As<Object>()->Get(w.context, w.string("cause"))).c_str());
  }
  printf("\n");
  isolate->SetCaptureStackTraceForUncaughtExceptions(true, 10, StackTrace::kDetailed);
  static std::string heard;
  const MessageCallback listener = [](Local<Message> message, Local<Value> data) { heard += text(Isolate::GetCurrent(), message->Get()) + " @" + std::to_string(message->GetLineNumber(Isolate::GetCurrent()->GetCurrentContext()).FromMaybe(-1)) + (data->IsUndefined() ? "" : " with " + text(Isolate::GetCurrent(), data)) + "; "; };
  isolate->AddMessageListener(listener, w.string("data"));
  {
    TryCatch outer(isolate);
    {
      TryCatch caught(isolate);
      ScriptOrigin origin(w.string("thrower.js"), 10, 5, true, 77, w.string("http://map"), false, false, false);
      Local<Script> script = Script::Compile(w.context, w.string("function f(a) {\n  if (a) throw new RangeError('deep');\n  return f(1);\n}\n f(0)"), &origin).ToLocalChecked();
      printf("%d", script->Run(w.context).IsEmpty());
      Local<Message> m = caught.Message();
      printf(" %d %d %d, %s: %s, line %d %d-%d %d-%d, %s, '%s', level %d, opaque %d shared %d\n", caught.HasCaught(), caught.CanContinue(), caught.HasTerminated(), w.text(m->GetScriptResourceName()).c_str(), w.text(m->Get()).c_str(), m->GetLineNumber(w.context).FromJust(), m->GetStartColumn(),
             m->GetEndColumn(), m->GetStartPosition(), m->GetEndPosition(), w.text(caught.Exception()).c_str(), w.text(m->GetSourceLine(w.context)).c_str(), m->ErrorLevel(), m->IsOpaque(), m->IsSharedCrossOrigin());
      printf("%s\n", w.text(caught.StackTrace(w.context)).c_str());
      Local<StackTrace> frames = Exception::GetStackTrace(caught.Exception());
      for (int i = 0; i < frames->GetFrameCount(); i++) {
        Local<StackFrame> f = frames->GetFrame(isolate, i);
        printf("  %s %s %d:%d eval %d new %d wasm %d user %d map %s\n", w.text(f->GetFunctionName()).c_str(), w.text(f->GetScriptName()).c_str(), f->GetLineNumber(), f->GetColumn(), f->IsEval(), f->IsConstructor(), f->IsWasm(), f->IsUserJavaScript(), w.text(f->GetScriptSourceMappingURL()).c_str());
      }
      Local<Message> again = Exception::CreateMessage(isolate, caught.Exception());
      printf("%s %d\n", w.text(again->Get()).c_str(), again->GetStackTrace()->GetFrameCount());
      caught.ReThrow();
    }
    printf("rethrown %d %s\n", outer.HasCaught(), w.text(outer.Exception()).c_str());
    outer.Reset();
    printf("reset %d\n", outer.HasCaught());
    outer.SetVerbose(true), outer.SetCaptureMessage(true);
    printf("verbose %d, %d", outer.IsVerbose(), Script::Compile(w.context, w.string("\n\nthrow 'loud'")).ToLocalChecked()->Run(w.context).IsEmpty());
    printf(" %d\n", Script::Compile(w.context, w.string("syntax error")).IsEmpty());
  }
  printf("heard: %s\n", heard.c_str());
  isolate->RemoveMessageListeners(listener);
  Local<Object> marked = Object::New(isolate);
  w.global("capture", Function::New(w.context, [](const FunctionCallbackInfo<Value>& info) {
                        printf("captured %d", Exception::CaptureStackTrace(info.GetIsolate()->GetCurrentContext(), info[0].As<Object>()).FromJust());
                        Local<StackTrace> now = StackTrace::CurrentStackTrace(info.GetIsolate(), 5, StackTrace::kOverview);
                        printf(", %d frames, first %s, script %s\n", now->GetFrameCount(), text(info.GetIsolate(), now->GetFrame(info.GetIsolate(), 0)->GetFunctionName()).c_str(), text(info.GetIsolate(), StackTrace::CurrentScriptNameOrSourceURL(info.GetIsolate())).c_str());
                        info.GetIsolate()->ThrowError("from a callback");
                      }).ToLocalChecked());
  w.global("marked", marked);
  w.eval("(function named() { capture(marked); })()");
  w.eval("marked.stack");
  isolate->SetPrepareStackTraceCallback([](Local<Context> context, Local<Value> error, Local<Array> sites) -> MaybeLocal<Value> { return String::Concat(Isolate::GetCurrent(), String::NewFromUtf8Literal(Isolate::GetCurrent(), "prepared "), Integer::New(Isolate::GetCurrent(), sites->Length())->ToString(context).ToLocalChecked()); });
  w.eval("(() => new Error('x').stack)()");

  section("termination");
  {
    TryCatch caught(isolate);
    std::thread stop([isolate] {
      std::this_thread::sleep_for(std::chrono::milliseconds(30));
      isolate->TerminateExecution();
    });
    printf("%d", Script::Compile(w.context, w.string("for (;;) {}")).ToLocalChecked()->Run(w.context).IsEmpty());
    stop.join();
    printf(" %d %d", caught.HasTerminated(), isolate->IsExecutionTerminating());
    isolate->CancelTerminateExecution();
    printf(" %d\n", isolate->IsExecutionTerminating());
  }
  w.eval("1 + 1");
  static int interrupted;
  std::thread ask([isolate] { isolate->RequestInterrupt([](Isolate*, void* data) { ++*static_cast<int*>(data); }, &interrupted); });
  ask.join();
  w.eval("for (let i = 0; i < 1e6; i++); 'after'");
  printf("interrupted %d\n", interrupted);
}

struct Greeting : Extension {
  Greeting() : Extension("embed/greeting", "native function greet(); function hello(x) { return greet(x) + '!'; }") {}
  Local<FunctionTemplate> GetNativeFunctionTemplate(Isolate* isolate, Local<String> name) override {
    printf("asks for %s\n", text(isolate, name).c_str());
    return FunctionTemplate::New(isolate, [](const FunctionCallbackInfo<Value>& info) { info.GetReturnValue().Set(String::Concat(info.GetIsolate(), String::NewFromUtf8Literal(info.GetIsolate(), "hello "), info[0].As<String>())); });
  }
};

void extensions(World& w) {
  section("v8-extension.h");
  const char* names[] = {"embed/greeting"};
  ExtensionConfiguration configuration(1, names);
  Local<Context> context = Context::New(w.isolate, &configuration);
  Context::Scope scope(context);
  printf("%s\n", w.text(Script::Compile(context, w.string("hello('you')")).ToLocalChecked()->Run(context)).c_str());
}

void access(World& w) {
  section("access checks");
  Local<ObjectTemplate> global = ObjectTemplate::New(w.isolate);
  global->SetAccessCheckCallback([](Local<Context>, Local<Object>, Local<Value> data) { return data.As<Number>()->Value() > 1; }, w.number(1));
  w.isolate->SetFailedAccessCheckCallbackFunction([](Local<Object>, AccessType type, Local<Value>) {
    printf("no access of kind %d\n", type);
    Isolate::GetCurrent()->ThrowError("no access");
  });
  Local<Context> other = Context::New(w.isolate, nullptr, global);
  other->SetSecurityToken(w.string("other"));
  w.global("other", other->Global());
  w.eval("other.x");
  other->SetSecurityToken(w.context->GetSecurityToken());
  w.eval("other.x");
  other->UseDefaultSecurityToken();
  w.eval("other.x = 1");
}

}  // namespace

int main(int argc, char** argv) {
  RegisterExtension(std::make_unique<Greeting>());
  Engine engine(argv[0], "--allow-natives-syntax --turbo-fast-api-calls");
  World w;
  templates(w), interceptors(w), functions(w), fast(w), exceptions(w), extensions(w), access(w);
}
