// v8-primitive.h, v8-primitive-object.h, v8-value.h, v8-object.h, v8-container.h, v8-date.h, v8-regexp.h, v8-json.h, v8-proxy.h, v8-promise.h, v8-external.h,
// v8-maybe.h, v8-data.h, v8-typed-array.h, v8-array-buffer.h, v8-local-handle.h
#include "common.h"

using namespace v8;

namespace {

struct OneByte : String::ExternalOneByteStringResource {
  explicit OneByte(std::string it) : it(std::move(it)) {}
  ~OneByte() override { gone++; }
  const char* data() const override { return it.data(); }
  size_t length() const override { return it.size(); }
  std::string it;
  static int gone;
};
int OneByte::gone = 0;

struct TwoByte : String::ExternalStringResource {
  explicit TwoByte(std::u16string it) : it(std::move(it)) {}
  ~TwoByte() override { gone++; }
  const uint16_t* data() const override { return reinterpret_cast<const uint16_t*>(it.data()); }
  size_t length() const override { return it.size(); }
  std::u16string it;
  static int gone;
};
int TwoByte::gone = 0;

void strings(World& w) {
  section("v8-primitive.h: strings");
  Isolate* isolate = w.isolate;
  const uint8_t latin[] = {'g', 'r', 0xfc, 'n'};
  const uint16_t wide[] = {0x4f60, 0x597d, '!', 0xd83d, 0xde00};
  Local<String> a = String::NewFromOneByte(isolate, latin, NewStringType::kInternalized, 4).ToLocalChecked(), b = String::NewFromTwoByte(isolate, wide, NewStringType::kNormal, 5).ToLocalChecked();
  Local<String> c = String::Concat(isolate, a, b), literal = String::NewFromUtf8Literal(isolate, "literal");
  printf("%s %s %s %s\n", w.text(a).c_str(), w.text(b).c_str(), w.text(c).c_str(), w.text(literal).c_str());
  printf("lengths %d %d %d, utf8 %zu, one byte %d %d %d %d\n", a->Length(), b->Length(), c->Length(), c->Utf8LengthV2(isolate), a->IsOneByte(), a->ContainsOnlyOneByte(), b->IsOneByte(), b->ContainsOnlyOneByte());
  char utf8[32];
  size_t read = 0;
  const size_t written = c->WriteUtf8V2(isolate, utf8, sizeof(utf8), String::WriteFlags::kNullTerminate, &read);
  printf("written %zu, read %zu: %s\n", written, read, utf8);
  uint16_t some[4] = {};
  c->WriteV2(isolate, 3, 3, some);
  printf("%x %x %x\n", some[0], some[1], some[2]);
  uint8_t bytes[4] = {};
  a->WriteOneByteV2(isolate, 1, 3, bytes);
  printf("%x %x %x\n", bytes[0], bytes[1], bytes[2]);
  {
    String::ValueView one(isolate, a), two(isolate, c);
    printf("views %d %u %c, %d %u %x\n", one.is_one_byte(), one.length(), one.data8()[0], two.is_one_byte(), two.length(), two.data16()[4]);
  }
  printf("equal %d %d, empty %d %d\n", a->StringEquals(String::NewFromUtf8(isolate, "gr\xc3\xbcn").ToLocalChecked()), a->StringEquals(b), String::Empty(isolate)->Length(), a->GetIdentityHash() != 0);

  Local<String> outside = String::NewExternalOneByte(isolate, new OneByte("from outside")).ToLocalChecked(), outside2 = String::NewExternalTwoByte(isolate, new TwoByte(u"von drau\u00dfen \u4f60")).ToLocalChecked();
  w.global("outside", outside), w.global("outside2", outside2);
  w.eval("outside + '|' + outside2 + '|' + outside.length + '|' + outside2.indexOf('dr') + '|' + /o.t/.exec(outside)");
  String::Encoding encoding;
  printf("external %d %d %d, %s, %zu", outside->IsExternal(), outside->IsExternalOneByte(), outside2->IsExternalTwoByte(), outside->GetExternalOneByteStringResource()->data(), outside2->GetExternalStringResource()->length());
  outside2->GetExternalStringResourceBase(&encoding);
  printf(", encoding %d\n", encoding);
  Local<String> mine = String::NewFromUtf8(isolate, "a string that becomes one from outside later on").ToLocalChecked();
  isolate->RequestGarbageCollectionForTesting(Isolate::kFullGarbageCollection);
  printf("can %d", mine->CanMakeExternal(String::ONE_BYTE_ENCODING));
  printf(", did %d", mine->MakeExternal(isolate, new OneByte("a string that becomes one from outside later on")));
  printf(", is %d %s\n", mine->IsExternalOneByte(), w.text(mine).c_str());
}

void numbers(World& w) {
  section("v8-primitive.h: numbers and others");
  Isolate* isolate = w.isolate;
  for (double x : {0.5, -0.0, 3e9, 1e300, -7.0, 42.0}) {
    Local<Value> v = Number::New(isolate, x);
    printf("%g: int32 %d uint32 %d number %d %g, ", x, v->IsInt32(), v->IsUint32(), v->IsNumber(), v.As<Number>()->Value());
    printf("to %d %u %lld %s\n", v->Int32Value(w.context).FromJust(), v->Uint32Value(w.context).FromJust(), static_cast<long long>(v->IntegerValue(w.context).FromJust()), w.text(v->ToDetailString(w.context).ToLocalChecked()).c_str());
  }
  printf("%lld %lld %d %u\n", static_cast<long long>(Integer::New(isolate, -5)->Value()), static_cast<long long>(Integer::NewFromUnsigned(isolate, 4000000000u)->Value()), Integer::New(isolate, -5).As<Int32>()->Value(),
         Integer::NewFromUnsigned(isolate, 4000000000u).As<Uint32>()->Value());
  const uint64_t words[] = {0x0123456789abcdef, 0xfedcba9876543210, 5};
  Local<BigInt> big = BigInt::NewFromWords(w.context, 1, 3, words).ToLocalChecked(), small = BigInt::New(isolate, -12), positive = BigInt::NewFromUnsigned(isolate, ~0ull);
  bool lossless = true;
  uint64_t back[4] = {};
  int sign = 0, count = 4;
  big->ToWordsArray(&sign, &count, back);
  printf("%s %s %s, words %d, sign %d count %d %llx %llx %llx\n", w.text(big).c_str(), w.text(small).c_str(), w.text(positive).c_str(), big->WordCount(), sign, count, static_cast<unsigned long long>(back[0]), static_cast<unsigned long long>(back[1]),
         static_cast<unsigned long long>(back[2]));
  printf("%lld", static_cast<long long>(small->Int64Value(&lossless)));
  printf(" %d, ", lossless);
  printf("%llu", static_cast<unsigned long long>(big->Uint64Value(&lossless)));
  printf(" %d\n", lossless);
  Local<Symbol> s = Symbol::New(isolate, w.string("mine")), f = Symbol::For(isolate, w.string("shared")), g = Symbol::ForApi(isolate, w.string("shared"));
  printf("symbols %s %s, same %d %d, iterator %s\n", w.text(s->Description(isolate)).c_str(), w.text(f->Description(isolate)).c_str(), f->StrictEquals(Symbol::For(isolate, w.string("shared"))), f->StrictEquals(g), w.text(Symbol::GetIterator(isolate)->Description(isolate)).c_str());
  for (auto get : {Symbol::GetAsyncIterator, Symbol::GetHasInstance, Symbol::GetIsConcatSpreadable, Symbol::GetMatch, Symbol::GetReplace, Symbol::GetSearch, Symbol::GetSplit, Symbol::GetToPrimitive, Symbol::GetToStringTag, Symbol::GetUnscopables, Symbol::GetDispose, Symbol::GetAsyncDispose})
    printf("%s ", w.text(get(isolate)->Description(isolate)).c_str());
  printf("\n%d %d %d %d\n", Undefined(isolate)->IsUndefined(), Null(isolate)->IsNull(), True(isolate)->IsTrue(), Boolean::New(isolate, false)->IsFalse());
  Local<PrimitiveArray> array = PrimitiveArray::New(isolate, 3);
  array->Set(isolate, 1, w.string("one"));
  printf("array %d %s %d\n", array->Length(), w.text(array->Get(isolate, 1)).c_str(), array->Get(isolate, 0)->IsUndefined());

  section("v8-primitive-object.h");
  Local<Value> all[] = {NumberObject::New(isolate, 1.5), BigIntObject::New(isolate, 77), BooleanObject::New(isolate, true), StringObject::New(isolate, w.string("boxed")), SymbolObject::New(isolate, s)};
  for (Local<Value> it : all) printf("%d%d%d%d%d ", it->IsNumberObject(), it->IsBigIntObject(), it->IsBooleanObject(), it->IsStringObject(), it->IsSymbolObject());
  printf("%g %s %d %s %s\n", all[0].As<NumberObject>()->ValueOf(), w.text(all[1].As<BigIntObject>()->ValueOf()).c_str(), all[2].As<BooleanObject>()->ValueOf(), w.text(all[3].As<StringObject>()->ValueOf()).c_str(),
         w.text(all[4].As<SymbolObject>()->ValueOf()->Description(isolate)).c_str());
}

void values(World& w) {
  section("v8-value.h");
  const char* sources[] = {"undefined", "null", "true", "1", "-1.5", "'s'", "Symbol.iterator", "10n", "({})", "[1]", "() => 1", "async () => 1", "function* g() {}; g", "g()", "/x/", "new Date(5)", "new Error('e')", "Promise.resolve(1)", "new Map", "new Set", "new Map().entries()",
                           "new Set().values()", "new WeakMap", "new WeakSet", "new WeakRef({})", "new ArrayBuffer(8)", "new SharedArrayBuffer(8)", "new Uint8Array(2)", "new Uint8ClampedArray(2)", "new Int8Array(2)", "new Int16Array(2)", "new Uint16Array(2)", "new Int32Array(2)",
                           "new Uint32Array(2)", "new Float32Array(2)", "new Float64Array(2)", "new BigInt64Array(2)", "new BigUint64Array(2)", "new DataView(new ArrayBuffer(4))", "new Proxy({}, {})", "(function() { return arguments; })()", "new WebAssembly.Memory({initial: 1})",
                           "new WebAssembly.Module(new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0]))", "Object(1)", "Object('x')", "globalThis"};
  using Test = bool (Value::*)() const;
  const Test tests[] = {&Value::IsUndefined, &Value::IsNull, &Value::IsNullOrUndefined, &Value::IsTrue, &Value::IsFalse, &Value::IsName, &Value::IsString, &Value::IsSymbol, &Value::IsFunction, &Value::IsArray, &Value::IsObject, &Value::IsBigInt, &Value::IsBoolean, &Value::IsNumber,
                        &Value::IsExternal, &Value::IsInt32, &Value::IsUint32, &Value::IsDate, &Value::IsArgumentsObject, &Value::IsNumberObject, &Value::IsStringObject, &Value::IsNativeError, &Value::IsRegExp, &Value::IsAsyncFunction, &Value::IsGeneratorFunction,
                        &Value::IsGeneratorObject, &Value::IsPromise, &Value::IsMap, &Value::IsSet, &Value::IsMapIterator, &Value::IsSetIterator, &Value::IsWeakMap, &Value::IsWeakSet, &Value::IsWeakRef, &Value::IsArrayBuffer, &Value::IsArrayBufferView, &Value::IsTypedArray,
                        &Value::IsUint8Array, &Value::IsUint8ClampedArray, &Value::IsInt8Array, &Value::IsUint16Array, &Value::IsInt16Array, &Value::IsUint32Array, &Value::IsInt32Array, &Value::IsFloat16Array, &Value::IsFloat32Array, &Value::IsFloat64Array, &Value::IsBigInt64Array,
                        &Value::IsBigUint64Array, &Value::IsDataView, &Value::IsSharedArrayBuffer, &Value::IsProxy, &Value::IsWasmMemoryObject, &Value::IsWasmModuleObject, &Value::IsWasmNull, &Value::IsModuleNamespaceObject,
                        &Value::IsDeferredModuleNamespaceObject, &Value::IsPrimitive};
  for (const char* source : sources) {
    Local<Value> v = w.run(source);
    printf("%s: %s ", source, w.text(v->TypeOf(w.isolate)).c_str());
    for (Test test : tests) printf("%d", (*v->*test)());
    TryCatch caught(w.isolate);
    printf(" %d %s", v->BooleanValue(w.isolate), v->ToBoolean(w.isolate)->Value() ? "yes" : "no");
    printf(" %s", w.text(v->ToPrimitive(w.context).FromMaybe(Local<Primitive>()).As<Value>()).c_str());
    printf(" %s", w.text(v->ToNumeric(w.context).FromMaybe(Local<Numeric>()).As<Value>()).c_str());
    printf(" %s", w.text(v->ToObject(w.context).FromMaybe(Local<Object>()).As<Value>()).c_str());
    printf(" %s\n", caught.HasCaught() ? w.text(caught.Exception()).c_str() : "-");
  }
  Local<Value> one = w.number(1), text = w.string("1");
  printf("%d %d %d, %s, %d\n", one->Equals(w.context, text).FromJust(), one->StrictEquals(text), one->SameValue(w.number(1)), w.text(text->ToBigInt(w.context).ToLocalChecked()).c_str(), text->ToArrayIndex(w.context).ToLocalChecked()->Value());
  printf("%d %d\n", w.run("[]")->InstanceOf(w.context, w.run("Array").As<Object>()).FromJust(), w.run("({})")->InstanceOf(w.context, w.run("Array").As<Object>()).FromJust());
  TypecheckWitness witness(w.isolate);
  Local<Value> shape = w.run("shape = {p: 1}"), same = w.run("({p: 2})"), other = w.run("[1]");
  witness.Update(shape);
  printf("witness %d %d\n", witness.Matches(shape), witness.Matches(other));
  (void)same;
}

void getter(Local<Name> name, const PropertyCallbackInfo<Value>& info) {
  info.GetReturnValue().Set(String::Concat(info.GetIsolate(), name.As<String>(), info.DataV2().As<String>()));
}
void setter(Local<Name> name, Local<Value> value, const PropertyCallbackInfo<Boolean>& info) {
  printf("set %s to %s\n", text(info.GetIsolate(), name).c_str(), text(info.GetIsolate(), value).c_str());
}

void objects(World& w) {
  section("v8-object.h");
  Isolate* isolate = w.isolate;
  Local<Context> context = w.context;
  Local<Object> o = Object::New(isolate);
  Local<String> x = w.string("x"), y = w.string("y"), z = w.string("z");
  printf("%d %d %d %d\n", o->Set(context, x, w.number(1)).FromJust(), o->CreateDataProperty(context, y, w.string("why")).FromJust(), o->Set(context, 3, w.number(3)).FromJust(), o->DefineOwnProperty(context, z, w.number(26), static_cast<PropertyAttribute>(ReadOnly | DontEnum)).FromJust());
  printf("%s %s %s %d\n", w.text(o->Get(context, x)).c_str(), w.text(o->Get(context, 3)).c_str(), w.text(o->TryGetWithNoSideEffects(context, z)).c_str(), o->GetPropertyAttributes(context, z).FromJust());
  {
    PropertyDescriptor data(w.number(5), true);
    data.set_enumerable(true), data.set_configurable(false);
    printf("descriptor %d%d%d%d%d%d%d\n", data.has_value(), data.has_get(), data.has_writable(), data.writable(), data.enumerable(), data.has_configurable(), data.configurable());
    printf("defined %d", o->DefineProperty(context, w.string("d"), data).FromJust());
    PropertyDescriptor accessor(w.run("(() => 'got')"), w.run("(v => { last = v })"));
    printf(" %d", o->DefineProperty(context, w.string("a"), accessor).FromJust());
    PropertyDescriptor plain(w.number(6)), empty;
    printf(" %d %d\n", o->DefineProperty(context, w.string("p"), plain).FromJust(), empty.has_value());
  }
  w.global("o", o);
  w.eval("o.a = 9; [last, o.a, o.d, o.p, JSON.stringify(Object.getOwnPropertyDescriptors(o))].join(' ')");
  printf("%s\n", w.text(JSON::Stringify(context, o->GetOwnPropertyDescriptor(context, z).ToLocalChecked()).ToLocalChecked()).c_str());
  printf("has %d %d %d, delete %d %d\n", o->Has(context, x).FromJust(), o->Has(context, 3).FromJust(), o->HasOwnProperty(context, w.string("toString")).FromJust(), o->Delete(context, x).FromJust(), o->Delete(context, 3).FromJust());
  o->SetAccessorProperty(w.string("both"), w.run("(function() { return this.y + '!'; })").As<Function>(), w.run("(function(v) { this.y = v; })").As<Function>());
  printf("%d", o->SetNativeDataProperty(context, w.string("native"), getter, setter, w.string("/data")).FromJust());
  printf(" %d\n", o->SetLazyDataProperty(context, w.string("lazy"), getter, w.string("/lazy")).FromJust());
  w.eval("o.both = 'new'; o.native = 12; [o.both, o.native, o.lazy, o.lazy].join()");
  Local<Private> secret = Private::New(isolate, w.string("secret")), known = Private::ForApi(isolate, w.string("known"));
  printf("private %d %d", o->SetPrivate(context, secret, w.number(7)).FromJust(), o->HasPrivate(context, known).FromJust());
  printf(" %s %d %s\n", w.text(o->GetPrivate(context, secret)).c_str(), o->DeletePrivate(context, secret).FromJust(), w.text(o->GetPrivate(context, secret)).c_str());
  printf("%s | %s | %s\n", w.text(o->GetPropertyNames(context).ToLocalChecked()).c_str(), w.text(o->GetOwnPropertyNames(context, ALL_PROPERTIES).ToLocalChecked()).c_str(),
         w.text(o->GetPropertyNames(context, KeyCollectionMode::kIncludePrototypes, ONLY_ENUMERABLE, IndexFilter::kSkipIndices, KeyConversionMode::kConvertToString).ToLocalChecked()).c_str());
  Local<Object> p = w.run("proto = {inherited: 1}").As<Object>();
  printf("prototype %d %d %s\n", o->SetPrototype(context, p).FromJust(), o->GetPrototype()->StrictEquals(p), w.text(o->GetRealNamedPropertyInPrototypeChain(context, w.string("inherited"))).c_str());
  printf("%s %s, hash %d, callable %d %d %d\n", w.text(o->ObjectProtoToString(context).ToLocalChecked()).c_str(), w.text(w.run("new (class Thing {})").As<Object>()->GetConstructorName()).c_str(), o->GetIdentityHash() == o->GetIdentityHash(), o->IsCallable(), w.run("Date").As<Object>()->IsCallable(),
         w.run("Date").As<Object>()->IsConstructor());
  Local<Object> clone = o->Clone(isolate);
  printf("clone %d %s, context %d, wrapper %d, code like %d\n", clone->StrictEquals(o), w.text(clone->Get(context, y)).c_str(), o->GetCreationContextChecked(isolate) == context, o->IsApiWrapper(), o->IsCodeLike(isolate));
  printf("sealed %d", o->SetIntegrityLevel(context, IntegrityLevel::kFrozen).FromJust());
  w.eval("Object.isFrozen(o)");
  Local<Value> arguments[] = {w.number(3), w.number(4)};
  printf("call %s, new %s\n", w.text(w.run("(function(a, b) { return this.k * a + b; })").As<Object>()->CallAsFunction(context, w.run("({k: 10})"), 2, arguments)).c_str(), w.text(w.run("Array").As<Object>()->CallAsConstructor(context, 2, arguments)).c_str());
  bool is_key_value = false;
  Local<Array> entries = w.run("new Map([[1, 'a'], [2, 'b']])").As<Object>()->PreviewEntries(&is_key_value).ToLocalChecked();
  printf("entries %s %d\n", w.text(entries).c_str(), is_key_value);
  Local<Name> names[] = {x, y};
  Local<Value> its[] = {w.number(1), w.number(2)};
  w.show("made at once", JSON::Stringify(context, Object::New(isolate, Null(isolate), names, its, 2)).ToLocalChecked());
}

void containers(World& w) {
  Isolate* isolate = w.isolate;
  Local<Context> context = w.context;
  section("v8-container.h");
  Local<Value> its[] = {w.number(1), w.string("two"), w.number(3)};
  Local<Array> a = Array::New(isolate, its, 3), empty = Array::New(isolate, 5);
  printf("%s %u %u\n", w.text(a).c_str(), a->Length(), empty->Length());
  int n = 0;
  Local<Array> made = Array::New(context, 4, [&]() -> MaybeLocal<Value> { return Number::New(isolate, n++ * 1.5); }).ToLocalChecked();
  double sum = 0;
  printf("%s", w.text(made).c_str());
  std::pair<Isolate*, double*> data{isolate, &sum};
  const auto each = [](uint32_t index, Local<Value> element, void* data) {
    *static_cast<std::pair<Isolate*, double*>*>(data)->second += element.As<Number>()->Value() * index;
    return index == 2 ? Array::CallbackResult::kBreak : Array::CallbackResult::kContinue;
  };
  printf(" %d %g\n", made->Iterate(context, each, &data).IsJust(), sum);
  Local<Map> map = Map::New(isolate);
  map->Set(context, w.string("k"), w.number(1)).ToLocalChecked()->Set(context, w.number(2), w.string("v")).ToLocalChecked();
  printf("map %zu %s %d %d %s", map->Size(), w.text(map->Get(context, w.number(2))).c_str(), map->Has(context, w.string("k")).FromJust(), map->Delete(context, w.string("k")).FromJust(), w.text(map->AsArray()).c_str());
  map->Clear();
  Local<Set> set = Set::New(isolate);
  (void)set->Add(context, w.number(1)).ToLocalChecked()->Add(context, w.number(1)).ToLocalChecked()->Add(context, w.string("s"));
  printf(" %zu, set %zu %s %d %d", map->Size(), set->Size(), w.text(set->AsArray()).c_str(), set->Has(context, w.number(1)).FromJust(), set->Delete(context, w.number(1)).FromJust());
  set->Clear();
  printf(" %zu\n", set->Size());

  section("v8-date.h, v8-regexp.h, v8-json.h, v8-proxy.h");
  Local<Date> date = Date::New(context, 86400000.0 * 365).ToLocalChecked().As<Date>();
  printf("%g %s %s, %s\n", date->ValueOf(), w.text(date->ToISOString()).c_str(), w.text(date->ToUTCString()).c_str(), w.text(Date::Parse(context, w.string("2026-12-20T00:00:00Z"))).c_str());
  Local<RegExp> regexp = RegExp::New(context, w.string("(\\d+)-(?<name>x+)"), static_cast<RegExp::Flags>(RegExp::kGlobal | RegExp::kIgnoreCase)).ToLocalChecked();
  printf("%s %d %s %s\n", w.text(regexp->GetSource()).c_str(), regexp->GetFlags(), w.text(regexp).c_str(), w.text(regexp->Exec(context, w.string("a 12-XX b")).ToLocalChecked().As<Value>()).c_str());
  {
    TryCatch caught(isolate);
    printf("limit %d", RegExp::NewWithBacktrackLimit(context, w.string("(a+)+b"), RegExp::kNone, 50).ToLocalChecked()->Exec(context, w.string("aaaaaaaaaaaaaaaaaaaaaaaac")).IsEmpty());
    printf(" %d", caught.HasCaught());
    printf(", bad %d %s\n", RegExp::New(context, w.string("("), RegExp::kNone).IsEmpty(), w.text(caught.Exception()).c_str());
  }
  Local<Value> parsed = JSON::Parse(context, w.string("{\"a\": [1, 2.5, \"x\", null, true], \"b\": {}}")).ToLocalChecked();
  printf("%s\n%s\n", w.text(JSON::Stringify(context, parsed).ToLocalChecked()).c_str(), w.text(JSON::Stringify(context, parsed, w.string("  ")).ToLocalChecked()).c_str());
  Local<Proxy> proxy = Proxy::New(context, a, w.run("({get(t, k) { return k === 'length' ? 99 : t[k]; }})").As<Object>()).ToLocalChecked();
  printf("proxy %s %s", w.text(proxy->Get(context, w.string("length"))).c_str(), w.text(proxy->GetTarget()).c_str());
  proxy->Revoke();
  printf(" %d\n", proxy->IsRevoked());
}

void promises(World& w) {
  Isolate* isolate = w.isolate;
  Local<Context> context = w.context;
  section("v8-promise.h");
  Local<Promise::Resolver> good = Promise::Resolver::New(context).ToLocalChecked(), bad = Promise::Resolver::New(context).ToLocalChecked();
  Local<Function> then = w.run("log = []; (function(v) { log.push(v); return v + 1; })").As<Function>();
  Local<Promise> next = good->GetPromise()->Then(context, then).ToLocalChecked(), caught = bad->GetPromise()->Catch(context, then).ToLocalChecked(), both = bad->GetPromise()->Then(context, then, then).ToLocalChecked();
  printf("%d %d", good->GetPromise()->State(), good->GetPromise()->HasHandler());
  printf(" %d %d", good->Resolve(context, w.number(10)).FromJust(), bad->Reject(context, w.number(20)).FromJust());
  isolate->PerformMicrotaskCheckpoint();
  printf(" %d %d, %s %s %s\n", good->GetPromise()->State(), bad->GetPromise()->State(), w.text(next->Result()).c_str(), w.text(caught->Result()).c_str(), w.text(both->Result()).c_str());
  both->MarkAsHandled(), both->MarkAsSilent();
  w.eval("log");

  section("v8-external.h, v8-maybe.h, v8-local-handle.h");
  int here = 5;
  Local<External> external = External::New(isolate, &here, kExternalPointerTypeTagDefault);
  printf("%d %d\n", external->IsExternal(), *static_cast<int*>(external->Value(kExternalPointerTypeTagDefault)));
  Maybe<int> nothing = Nothing<int>(), just = Just(4);
  printf("%d %d %d %d\n", nothing.IsNothing(), nothing.FromMaybe(3), just.ToChecked(), just == nothing);
  auto escape = [&]() -> Local<Value> {
    EscapableHandleScope scope(isolate);
    for (int i = 0; i < 3000; i++) Number::New(isolate, i + 0.5);  // more than one block of handles
    return scope.Escape(w.string("escaped"));
  };
  printf("%s, handles %d\n", w.text(escape()).c_str(), HandleScope::NumberOfHandles(isolate) > 0);
  LocalVector<Value> vector(isolate);
  for (int i = 0; i < 20; i++) vector.push_back(w.number(i));
  isolate->RequestGarbageCollectionForTesting(Isolate::kFullGarbageCollection);
  printf("%s %zu\n", w.text(vector[17]).c_str(), vector.size());
  { SealHandleScope sealed(isolate); }
}

void buffers(World& w) {
  Isolate* isolate = w.isolate;
  Local<Context> context = w.context;
  section("v8-array-buffer.h");
  Local<ArrayBuffer> a = ArrayBuffer::New(isolate, 16);
  static_cast<uint8_t*>(a->Data())[3] = 200;
  w.global("a", a);
  w.eval("new Uint8Array(a)");
  static int freed = 0;
  // In the sandbox, so it comes from the allocator.
  char* own = static_cast<char*>(w.allocator->Allocate(32));
  strcpy(own, "bytes of mine");
  {
    const auto free = [](void* data, size_t length, void* allocator) { freed += static_cast<int>(length) + 1, static_cast<ArrayBuffer::Allocator*>(allocator)->Free(data, length); };
    std::unique_ptr<BackingStore> store = ArrayBuffer::NewBackingStore(own, 32, free, w.allocator.get());
    std::shared_ptr<BackingStore> shared = std::move(store);
    Local<ArrayBuffer> b = ArrayBuffer::New(isolate, shared);
    printf("%zu %d %d %d, shared by %d\n", b->ByteLength(), b->IsDetachable(), shared->IsShared(), shared->IsResizableByUserJavaScript(), shared.use_count() > 1);
    w.global("b", b);
    w.eval("String.fromCharCode(...new Uint8Array(b, 0, 13))");
    printf("detached %d %d", b->Detach(Local<Value>()).FromJust(), b->WasDetached());
    w.eval("b.byteLength");
    printf("freed %d", freed);
  }
  printf(" %d\n", freed);
  std::unique_ptr<BackingStore> grows = ArrayBuffer::NewResizableBackingStore(8, 64);
  Local<ArrayBuffer> r = ArrayBuffer::New(isolate, std::shared_ptr<BackingStore>(std::move(grows)));
  w.global("r", r);
  w.eval("r.resize(24); r.byteLength + ' of ' + r.maxByteLength");
  printf("%zu %zu, max %zu, limit %d\n", r->ByteLength(), r->GetBackingStore()->ByteLength(), r->MaxByteLength(), ArrayBuffer::MaybeNew(isolate, 8).IsEmpty());
  Local<SharedArrayBuffer> s = SharedArrayBuffer::New(isolate, SharedArrayBuffer::NewBackingStore(isolate, 8));
  printf("shared %zu %d\n", s->ByteLength(), s->GetBackingStore()->IsShared());

  section("v8-typed-array.h");
  Local<ArrayBuffer> c = ArrayBuffer::New(isolate, 64);
  for (int i = 0; i < 64; i++) static_cast<uint8_t*>(c->Data())[i] = static_cast<uint8_t>(i * 3);
  Local<TypedArray> all[] = {Uint8Array::New(c, 8, 3),   Uint8ClampedArray::New(c, 8, 3), Int8Array::New(c, 40, 3),    Uint16Array::New(c, 8, 3),   Int16Array::New(c, 40, 3),    Uint32Array::New(c, 8, 3), Int32Array::New(c, 8, 3),
                             Float16Array::New(c, 8, 3), Float32Array::New(c, 8, 3),      Float64Array::New(c, 8, 3), BigInt64Array::New(c, 8, 3), BigUint64Array::New(c, 8, 3), Uint8Array::New(s, 0, 2)};
  for (Local<TypedArray> it : all) printf("%zu %zu %zu %d: %s\n", it->Length(), it->ByteLength(), it->ByteOffset(), it->HasBuffer(), w.text(it).c_str());
  Local<DataView> view = DataView::New(c, 4, 8);
  uint8_t copied[8] = {};
  printf("view %zu %zu, copied %zu %d %d\n", view->ByteOffset(), view->ByteLength(), view->CopyContents(copied, 8), copied[0], copied[7]);
  uint8_t storage[64];
  MemorySpan<uint8_t> contents = w.run("new Uint8Array([9, 8, 7])").As<ArrayBufferView>()->GetContents({storage, sizeof(storage)});
  printf("contents %zu %d %d\n", contents.size(), contents[0], contents[2]);
  (void)context;
}

}  // namespace

int main(int argc, char** argv) {
  Engine engine(argv[0], "--expose-gc");
  {
    World w;
    strings(w), numbers(w), values(w), objects(w), containers(w), promises(w), buffers(w);
  }
  printf("gone %d %d\n", OneByte::gone, TwoByte::gone);
}
