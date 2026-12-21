// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/json/json-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::imports::{
    append_value, assign_value, construct_11, construct_copy_value, construct_from_bool, construct_from_f64_2,
    construct_from_string, construct_from_value_type, index_string, write_string,
};
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{GarbageCollectionType, Isolate, IsolateScope};
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_primitive::{NewStringType, String};
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::json::value::{ARRAY_VALUE, NULL_VALUE, OBJECT_VALUE, Value};
use crate::lib::json::writer::{StreamWriterBuilder, StreamWriterFactory};
use crate::lib::map::{MapValueString, ne_tree_const_iterator};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalScriptOrigin};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::TupleTuple;
use crate::lib::variant::{CopyConstructorStringTuple, TraitsString, VariantCopyableAny, variant};
use crate::lib::vector::vector;
use crate::src::copies::lib::tuple::TupleBool;
use crate::src::flags::flags::V8_FLAGS;
use crate::test_::unittests::copies::lib::tuple::{
    TupleCopyableAny, TupleF64, TupleFnMapImpl, TupleStringArbitraryImplString, TupleStringBasicStringI8,
    TupleValueDomain,
};
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    DomainBuilder, arbitrary_bool, arbitrary_f64, arbitrary_string, container_of, just_value, map, map_bool, map_f64,
    map_of, one_of_fn, one_of_value,
};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapter, GoogleTestFixtureAdapterVtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::AggregateOfImplStringValue;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImplBool, ArbitraryImplF64, ArbitraryImplString,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, SequenceContainerOfImplValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImplBool, MapImplF64, MapImplStringBasicString, MapImplStringMap, MapImplValue, MapImplValueVector,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{OneOfImplMapImpl, OneOfImplValue};
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixtureVtable};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBase1, Registration, RegistrationDefaultRegistrationBase, RegistrationWithDomainsBase,
    get_registration_with_fixture,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestSetupShouldBeSpelledSetUp};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONTest {
    pub base_fixture: TestWithContext,
    pub context: Local<Context>,
    pub isolate: Ptr<Isolate>,
    pub base_instantiation_type: PerFuzzTestFixture,
}

rt::derives!(JSONTest, base_fixture: TestWithContext);

impl JSONTest {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<u8>().add(offset_of!(Self, base_instantiation_type)).cast::<PerFuzzTestFixture>().m() =
            PerFuzzTestFixture::new();
        self.construct_base(JSON_TEST_VTT.p().cast());
    }

    #[inline]
    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.p().cast::<GoogleTestFixtureAdapter<TestWithContext>>().construct_base(vtt.add(1));
        *self.p().cast::<Ptr<rt::Table>>().m() = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.m().context = self.context();
        self.m().isolate = TestWithIsolate::isolate(self);
        V8_FLAGS.expose_gc.set(true);
        let _isolate_scope = rt::scoped(IsolateScope::new(self.isolate));
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
        rt::object!(context_scope = ContextScope::construct(self.context));
        rt::object!(try_catch = TryCatch::construct(self.isolate));
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<JSONTestVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(JSON_TEST_VTT.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base_instantiation_type)).cast::<PerFuzzTestFixture>().destroy();
    }

    #[inline]
    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.p().cast::<GoogleTestFixtureAdapter<TestWithContext>>().destroy_base(vtt.add(1));
    }

    pub unsafe fn parse_valid_json_p_plain(p0: *mut Self, p1: *const string) { (*p0).parse_valid_json_p(Ptr::new(p1)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONTestVtable {
    pub destroy: unsafe fn(*mut JSONTest),
    pub delete: unsafe fn(*mut JSONTest),
    pub set_up: unsafe fn(*mut JSONTest),
    pub tear_down: unsafe fn(*mut JSONTest),
    pub test_body: unsafe fn(*mut JSONTest),
    pub setup: unsafe fn(*mut JSONTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_TEST_VTABLE: rt::Const<(rt::VTableOf<JSONTestVtable, 1>, rt::VTableOf<PerFuzzTestFixtureVtable, 3>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [offset_of!(JSONTest, base_instantiation_type) as isize],
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: JSONTestVtable {
                destroy: |p0| unsafe { (*p0).destroy() },
                delete: |p0| unsafe {
                    (*p0).destroy();
                    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
                },
                set_up: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithContext>).set_up() },
                tear_down: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithContext>).tear_down() },
                test_body: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithContext>).test_body() },
                setup: |p0| unsafe {
                    let p_ = Ptr::new(p0 as *mut Test).setup();
                    p_.raw()
                },
            },
        },
        rt::VTableOf {
            offsets: [
                -(offset_of!(JSONTest, base_instantiation_type) as isize),
                -(offset_of!(JSONTest, base_instantiation_type) as isize),
                -(offset_of!(JSONTest, base_instantiation_type) as isize),
            ],
            offset_to_top: -(offset_of!(JSONTest, base_instantiation_type) as isize),
            type_info: ptr::null(),
            slots: PerFuzzTestFixtureVtable {
                destroy: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(JSONTest, base_instantiation_type))
                        .cast::<JSONTest>()
                        .destroy()
                },
                delete: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(JSONTest, base_instantiation_type))
                        .cast::<JSONTest>()
                        .destroy();
                    rt::operator_delete(
                        Ptr::new(p0 as *mut u8).sub(offset_of!(JSONTest, base_instantiation_type)).cast::<rt::c_void>(),
                    );
                },
                set_up: |p0| unsafe {
                    Ptr::new(p0 as *mut u8).sub(104).cast::<GoogleTestFixtureAdapter<TestWithContext>>().set_up()
                },
                tear_down: |p0| unsafe {
                    Ptr::new(p0 as *mut u8).sub(104).cast::<GoogleTestFixtureAdapter<TestWithContext>>().tear_down()
                },
            },
        },
    ));

static JSON_TEST_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable<TestWithContext>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [104],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GoogleTestFixtureAdapterVtable::<TestWithContext> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { (*p0).set_up() },
            tear_down: |p0| unsafe { (*p0).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTableOf {
        offsets: [-104, -104, -104],
        offset_to_top: -104,
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(104).cast::<GoogleTestFixtureAdapter<TestWithContext>>().destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(104).cast::<GoogleTestFixtureAdapter<TestWithContext>>().destroy();
                rt::operator_delete(Ptr::new(p0 as *mut u8).sub(104).cast::<rt::c_void>());
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(104).cast::<GoogleTestFixtureAdapter<TestWithContext>>().set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(104).cast::<GoogleTestFixtureAdapter<TestWithContext>>().tear_down()
            },
        },
    },
));
pub static JSON_TEST_VTT: rt::Const<[Ptr<rt::Table>; 4]> = rt::Const::new([
    Ptr::new(rt::table!(JSON_TEST_VTABLE)),
    Ptr::new(rt::table!(JSON_TEST_VTT_TABLES)),
    Ptr::new(rt::table!(JSON_TEST_VTT_TABLES, 1)),
    Ptr::new(rt::table!(JSON_TEST_VTABLE, 1)),
]);

pub unsafe fn to_json_array_plain(p0: *mut Value, p1: *const vector<Value, allocator<Value>>) {
    to_json_array(Ptr::new(p0), Ptr::new(p1))
}

// Utilities to construct and transform json values.

pub unsafe fn to_json_array(ret: Ptr<Value>, vec: Ptr<vector<Value, allocator<Value>>>) {
    construct_from_value_type(ret.raw(), ARRAY_VALUE);
    let _result = rt::guard(ret);
    let begin = vec.begin();
    let end = vec.end();
    while !eq_wrap_iter(begin, end) {
        {
            rt::local!(elem, Value);
            construct_copy_value(elem.raw(), begin.deref().raw());
            let _elem = rt::guard(elem);
            append_value(ret.raw(), elem.raw());
        }
        begin.inc();
    }
    core::mem::forget(_result);
}

pub unsafe fn to_json_object_plain(p0: *mut Value, p1: *const MapValueString) {
    to_json_object(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn to_json_object(ret: Ptr<Value>, map: Ptr<MapValueString>) {
    construct_from_value_type(ret.raw(), OBJECT_VALUE);
    let _result = rt::guard(ret);
    let begin = map.begin();
    let end = map.end();
    while ne_tree_const_iterator(begin, end) {
        let parts = begin.deref();
        let key = parts.first.p();
        let val = parts.second.p();
        assign_value(index_string(ret.raw(), key.raw()), val.raw());
        begin.inc();
    }
    core::mem::forget(_result);
}

pub unsafe fn to_json_string_plain(p0: *mut string, p1: *const Value) { to_json_string(Ptr::new(p0), Ptr::new(p1)) }

pub unsafe fn to_json_string(ret: Ptr<string>, val: Ptr<Value>) {
    rt::local!(wbuilder, StreamWriterBuilder);
    construct_11(wbuilder.raw());
    let _wbuilder = rt::guard(wbuilder);
    write_string(ret.raw(), wbuilder.raw() as *const StreamWriterFactory, val.raw());
}

// FuzzTest domain construction.

pub unsafe fn just_json_null_ptr(ret: Ptr<Domain<Value>>) {
    *ret.m() = {
        rt::temp!(t, Value);
        construct_from_value_type(t.p().raw(), NULL_VALUE);
        rt::object!(ElementOfImpl<Value>, t_2 = just_value(t.live()));
        Domain::new_2::<ElementOfImpl<Value>, ElementOfImplCorpusType>(t_2.cast())
    };
}

pub unsafe fn arbitrary_json_primitive_bool(ret: Ptr<Domain<Value>>) {
    *ret.m() = {
        let a = ArbitraryJsonPrimitiveClosure::<bool> { _empty: 0, _of: PhantomData };
        rt::object!(ArbitraryImplBool, t = arbitrary_bool());
        rt::object!(MapImplBool, t_2 = map_bool(a, t));
        Domain::<Value>::new::<MapImplBool, TupleBool>(t_2.cast())
    };
}

pub unsafe fn arbitrary_json_primitive_f64(ret: Ptr<Domain<Value>>) {
    *ret.m() = {
        let a = ArbitraryJsonPrimitiveClosure::<f64> { _empty: 0, _of: PhantomData };
        rt::object!(ArbitraryImplF64, t = arbitrary_f64());
        rt::object!(MapImplF64, t_2 = map_f64(a, t));
        Domain::<Value>::new::<MapImplF64, TupleF64>(t_2.cast())
    };
}

pub unsafe fn arbitrary_json_primitive_string(ret: Ptr<Domain<Value>>) {
    *ret.m() = {
        let a = ArbitraryJsonPrimitiveClosure::<string> { _empty: 0, _of: PhantomData };
        rt::object!(ArbitraryImplString, t = arbitrary_string());
        rt::object!(
            MapImplStringBasicString,
            t_2 = map::<
                ArbitraryJsonPrimitiveClosure<string>,
                ArbitraryImplString,
                Value,
                TupleStringBasicStringI8,
                TupleStringArbitraryImplString,
                vector<Value, allocator<Value>>,
            >(a, t)
        );
        Domain::<Value>::new::<MapImplStringBasicString, TupleStringBasicStringI8>(t_2.cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryJsonPrimitiveClosure<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl ArbitraryJsonPrimitiveClosure<string> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<Value>, val: Ptr<string>) { construct_from_string(ret.raw(), val.raw()); }
}

impl ArbitraryJsonPrimitiveClosure<bool> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<Value>, val: bool) { construct_from_bool(ret.raw(), val); }
}

impl ArbitraryJsonPrimitiveClosure<f64> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<Value>, val: f64) { construct_from_f64_2(ret.raw(), val); }
}

pub unsafe fn leaf_json(ret: Ptr<Domain<Value>>) {
    *ret.m() = {
        rt::object!(Domain<Value>, t = just_json_null_ptr());
        rt::object!(Domain<Value>, t_2 = arbitrary_json_primitive_bool());
        rt::object!(Domain<Value>, t_3 = arbitrary_json_primitive_f64());
        rt::object!(Domain<Value>, t_4 = arbitrary_json_primitive_string());
        rt::object!(OneOfImplValue, t_5 = one_of_value(t, t_2, t_3, t_4));
        Domain::<Value>::new::<OneOfImplValue, VariantCopyableAny>(t_5.cast())
    };
}

pub unsafe fn arbitrary_json(ret: Ptr<Domain<Value>>) {
    rt::scoped!(DomainBuilder, builder = DomainBuilder::new());
    rt::object!(Domain<Value>, leaf_domain = leaf_json());
    rt::local!(json_array, SequenceContainerOfImplValue);
    {
        rt::object!(Domain<Value>, t = builder.get(string_view::of(c"json")));
        container_of(json_array, t);
    }
    let _json_array = rt::guard(json_array);
    rt::local!(array_domain, MapImplValueVector);
    {
        let a = Some(to_json_array_plain as unsafe fn(*mut Value, *const vector<Value, allocator<Value>>));
        rt::object!(t = SequenceContainerOfImplValue::construct_copy(json_array));
        map::<Option<unsafe fn(*mut Value, *const vector<Value, allocator<Value>>)>, _, _, _, _, _>(array_domain, a, t);
    }
    let _array_domain = rt::guard(array_domain);
    rt::local!(json_object, AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>);
    {
        rt::object!(ArbitraryImplString, t = arbitrary_string());
        rt::object!(Domain<Value>, t_2 = builder.get(string_view::of(c"json")));
        map_of(json_object, t, t_2);
    }
    let _json_object = rt::guard(json_object);
    rt::local!(object_domain, MapImplStringMap);
    {
        let a = Some(to_json_object_plain as unsafe fn(*mut Value, *const MapValueString));
        rt::object!(AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>, t = <AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>::construct_copy(json_object));
        map::<Option<unsafe fn(*mut Value, *const MapValueString)>, _, _, _, _, _>(object_domain, a, t);
    }
    let _object_domain = rt::guard(object_domain);
    {
        let a = string_view::of(c"json");
        rt::object!(
            Domain<Value>,
            t = Domain::<Value>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(leaf_domain)
        );
        rt::object!(t_2 = MapImplValueVector::construct_copy(array_domain));
        rt::object!(t_3 = MapImplStringMap::construct_copy(object_domain));
        rt::object!(
            OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>,
            t_4 = one_of_fn(t, t_2, t_3)
        );
        rt::scoped!(
            Domain<Value>,
            t_5 = Domain::<Value>::new::<
                OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>,
                variant<TraitsString, CopyConstructorStringTuple>,
            >(t_4.cast())
        );
        builder.set(a, t_5.p());
    }
    builder.finalize(ret, string_view::of(c"json"));
}

impl JSONTest {
    // Fuzz tests.

    pub unsafe fn parse_valid_json_p(&self, input: Ptr<string>) {
        let mut source = Local::<String>::new();
        if !String::new_from_utf8(self.isolate, input.c_str(), NewStringType::Normal, input.size() as i32)
            .to_local(source.p())
        {
            return;
        }
        JSON::parse(self.context, source, OptionalScriptOrigin::from_nullopt_t(NULLOPT)).is_empty();
        self.isolate.request_garbage_collection_for_testing(GarbageCollectionType::FullGarbageCollection);
    }
}

pub static FUZZTEST_REG_JSON_TEST_PARSE_VALID_JSON_P: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_json_test_parse_valid_json_p() {
    _ = {
        rt::temp!(t, string);
        rt::temp!(t_5, string);
        rt::temp!(t_6, string);
        rt::temp!(t_2, RegistrationDefaultRegistrationBase<JSONTest, rt::MemberFn, DefaultRegistrationBase1<string>>);
        rt::temp!(t_4, Domain<Value>);
        rt::temp!(t_3, MapImplValue);
        rt::temp!(t_7, Registration<JSONTest, rt::MemberFn, RegistrationWithDomainsBase<TupleStringBasicStringI8>>);
        *Ptr::to(&mut RegistrationToken { _empty: 0 }).assign::<RegistrationWithDomainsBase<TupleStringBasicStringI8>, JSONTest, TupleStringBasicStringI8, _, _, _, _, _, _, (), (), _, _, _, _>({
            *t.p().m() = string::with_value(c"JSONTest".p(), rt::zeroed!(allocator<i8>));
            let a = t.live();
            *t_5.p().m() = string::with_value(c"ParseValidJsonP".p(), rt::zeroed!(allocator<i8>));
            let a_2 = t_5.live();
            *t_6.p().m() = string::with_value(c"../../test/unittests/json/json-unittest.cc".p(), rt::zeroed!(allocator<i8>));
            get_registration_with_fixture::<JSONTest, DefaultRegistrationBase1<string>>(t_2.p(), a, a_2, t_6.live(), 105, rt::MemberFn::new(JSONTest::parse_valid_json_p_plain as unsafe fn(*mut JSONTest, *const string)));
            t_2.live().with_domains_move::<MapImplValue, TupleStringBasicStringI8, TupleTuple<TupleCopyableAny>, TupleFnMapImpl>(t_7.p(), {
                let a_3 = Some(to_json_string_plain as unsafe fn(*mut string, *const Value));
                arbitrary_json(t_4.p());
                map::<Option<unsafe fn(*mut string, *const Value)>, Domain<Value>, string, TupleCopyableAny, TupleValueDomain, vector<string, allocator<string>>>(t_3.p(), a_3, t_4.live());
                t_3.live()
            });
            t_7.live()
        })
    };
}
