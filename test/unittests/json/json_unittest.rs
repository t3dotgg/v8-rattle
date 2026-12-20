// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/json/json-unittest.cc

use crate::imports::{
    append_value, assign_value, construct_11, construct_copy_value, construct_from_bool, construct_from_f64_2,
    construct_from_string, construct_from_value_type, index_string, write_string,
};
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{GarbageCollectionType, Isolate, IsolateScope};
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_primitive::{NewStringType, String};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::json::value::{ARRAY_VALUE, NULL_VALUE, OBJECT_VALUE, Value};
use crate::lib::json::writer::{StreamWriterBuilder, StreamWriterFactory};
use crate::lib::map::{MapConstIteratorValue, MapValueString, ne_tree_const_iterator};
use crate::lib::memory::{ConstructWithDomain, Delete, allocator, default_delete, unique_ptr};
use crate::lib::optional::{NULLOPT, OptionalScriptOrigin};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::TreeNodeValue;
use crate::lib::tuple::TupleVector;
use crate::lib::variant::{CopyConstructorStringTuple, TraitsString, VariantCopyableAny, variant};
use crate::lib::vector::vector;
use crate::src::base::lazy_instance::Construct;
use crate::src::copies::lib::tuple::TupleBool;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::test_::unittests::copies::lib::tuple::{
    TupleBoolArbitraryImpl, TupleF64, TupleF64ArbitraryImpl, TupleStringArbitraryImplString,
    TupleStringBasicStringCopyableAny, TupleStringBasicStringI8, TupleStringMap,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::domain_core;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::domain_core::{
    arbitrary_string, just_value, map_of, one_of_fn, one_of_value,
};
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    DomainBuilder, container_of_vector_domain, map, map_arbitrary_json_primitive_closure, map_fn,
};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapter, GoogleTestFixtureAdapterVtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::AggregateOfImplStringValue;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImplBool, ArbitraryImplF64, ArbitraryImplString,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, SequenceContainerOfImplValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{DomainBase, DomainBaseValueDomain};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::DomainModel;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    CallWithVal, MapImpl, MapImplStringBasicString, MapImplStringMap, MapImplValue, MapImplValueVector, New,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONTest {
    pub base_fixture: TestWithContext,
    pub context: Local<Context>,
    pub isolate: *mut Isolate,
    pub base_instantiation_type: PerFuzzTestFixture,
}

impl JSONTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *((this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture) =
            PerFuzzTestFixture::new();
        Self::construct_base(this, JSON_TEST_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapter::<TestWithContext>::construct_base(
            this as *mut GoogleTestFixtureAdapter<TestWithContext>,
            vtt.add(1),
        );
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        (*this).context = TestWithContext::context(this as *const TestWithContext);
        (*this).isolate = TestWithIsolate::isolate(this as *const TestWithIsolate);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).expose_gc, true);
        let _isolate_scope = rt::scoped(IsolateScope::new((*this).isolate));
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
        rt::object!(context_scope = ContextScope::construct((*this).context));
        rt::object!(try_catch = TryCatch::construct((*this).isolate));
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const JSONTestVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, JSON_TEST_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::destroy(
            (this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapter::<TestWithContext>::destroy_base(
            this as *mut GoogleTestFixtureAdapter<TestWithContext>,
            vtt.add(1),
        );
    }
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
            type_info: std::ptr::null(),
            slots: JSONTestVtable {
                destroy: JSONTest::destroy,
                delete: |p0| unsafe {
                    JSONTest::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                set_up: |p0| unsafe {
                    GoogleTestFixtureAdapter::<TestWithContext>::set_up(
                        p0 as *mut GoogleTestFixtureAdapter<TestWithContext>,
                    )
                },
                tear_down: |p0| unsafe {
                    GoogleTestFixtureAdapter::<TestWithContext>::tear_down(
                        p0 as *mut GoogleTestFixtureAdapter<TestWithContext>,
                    )
                },
                test_body: |p0| unsafe {
                    GoogleTestFixtureAdapter::<TestWithContext>::test_body(
                        p0 as *mut GoogleTestFixtureAdapter<TestWithContext>,
                    )
                },
                setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            },
        },
        rt::VTableOf {
            offsets: [
                -(offset_of!(JSONTest, base_instantiation_type) as isize),
                -(offset_of!(JSONTest, base_instantiation_type) as isize),
                -(offset_of!(JSONTest, base_instantiation_type) as isize),
            ],
            offset_to_top: -(offset_of!(JSONTest, base_instantiation_type) as isize),
            type_info: std::ptr::null(),
            slots: PerFuzzTestFixtureVtable {
                destroy: |p0| unsafe {
                    JSONTest::destroy(
                        (p0 as *mut u8).sub(offset_of!(JSONTest, base_instantiation_type)) as *mut JSONTest
                    )
                },
                delete: |p0| unsafe {
                    JSONTest::destroy(
                        (p0 as *mut u8).sub(offset_of!(JSONTest, base_instantiation_type)) as *mut JSONTest
                    );
                    rt::operator_delete(
                        (p0 as *mut u8).sub(offset_of!(JSONTest, base_instantiation_type)) as *mut rt::c_void
                    );
                },
                set_up: |p0| unsafe {
                    GoogleTestFixtureAdapter::<TestWithContext>::set_up(
                        (p0 as *mut u8).sub(104) as *mut GoogleTestFixtureAdapter<TestWithContext>
                    )
                },
                tear_down: |p0| unsafe {
                    GoogleTestFixtureAdapter::<TestWithContext>::tear_down(
                        (p0 as *mut u8).sub(104) as *mut GoogleTestFixtureAdapter<TestWithContext>
                    )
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
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapterVtable::<TestWithContext> {
            destroy: GoogleTestFixtureAdapter::<TestWithContext>::destroy,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: GoogleTestFixtureAdapter::<TestWithContext>::set_up,
            tear_down: GoogleTestFixtureAdapter::<TestWithContext>::tear_down,
            test_body: GoogleTestFixtureAdapter::<TestWithContext>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [-104, -104, -104],
        offset_to_top: -104,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::destroy(
                    (p0 as *mut u8).sub(104) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::destroy(
                    (p0 as *mut u8).sub(104) as *mut GoogleTestFixtureAdapter<TestWithContext>
                );
                rt::operator_delete((p0 as *mut u8).sub(104) as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::set_up(
                    (p0 as *mut u8).sub(104) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::tear_down(
                    (p0 as *mut u8).sub(104) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
        },
    },
));
pub static JSON_TEST_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    rt::table!(JSON_TEST_VTABLE),
    rt::table!(JSON_TEST_VTT_TABLES),
    rt::table!(JSON_TEST_VTT_TABLES, 1),
    rt::table!(JSON_TEST_VTABLE, 1),
]);

rt::forward!(JSONTest as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(JSONTest as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

// Utilities to construct and transform json values.

pub unsafe fn to_json_array(ret: *mut Value, vec: *const vector<Value, allocator<Value>>) {
    construct_from_value_type(ret, ARRAY_VALUE);
    let _result = rt::guard(ret);
    let mut begin = vector::<Value, allocator<Value>>::begin(vec);
    let end = vector::<Value, allocator<Value>>::end(vec);
    while !eq_wrap_iter_wrap_iter::<Value>(begin, end) {
        {
            rt::object!(Value, elem = construct_copy_value(begin.deref()));
            append_value(ret, elem);
        }
        __wrap_iter::<*const Value>::inc(&raw mut begin);
    }
    core::mem::forget(_result);
}

pub unsafe fn to_json_object(ret: *mut Value, map: *const MapValueString) {
    construct_from_value_type(ret, OBJECT_VALUE);
    let _result = rt::guard(ret);
    let mut begin = MapValueString::begin(map);
    let end = MapValueString::end(map);
    while ne_tree_const_iterator::<string, Value, TreeNodeValue>(begin, end) {
        let parts = MapConstIteratorValue::deref(&raw const begin);
        let key = &raw const (*parts).first;
        let val = &raw const (*parts).second;
        assign_value(index_string(ret, key), val);
        MapConstIteratorValue::inc(&raw mut begin);
    }
    core::mem::forget(_result);
}

pub unsafe fn to_json_string(ret: *mut string, val: *const Value) {
    rt::object!(StreamWriterBuilder, wbuilder = construct_11());
    write_string(ret, wbuilder as *const StreamWriterFactory, val);
}

// FuzzTest domain construction.

pub unsafe fn just_json_null_ptr(ret: *mut Domain<Value>) {
    *ret = {
        rt::temp!(t, Value);
        rt::temp!(t_2, ElementOfImpl<Value>);
        just_value(t_2.p(), {
            construct_from_value_type(t.p(), NULL_VALUE);
            t.live()
        });
        Domain::<Value>::new_2::<ElementOfImpl<Value>, ElementOfImplCorpusType>(
            t_2.live() as *mut DomainBase<ElementOfImpl<Value>, Value, ElementOfImplCorpusType>
        )
    };
}

pub unsafe fn arbitrary_json_primitive<T: Copy, T_2: Copy, U: Copy, V: Copy>(ret: *mut Domain<Value>)
where
    DomainModel<MapImpl<ArbitraryJsonPrimitiveClosure<T_2>, T, Value, U, V>, Value>: rt::Destroy
        + domain_base::Construct<MapImpl<ArbitraryJsonPrimitiveClosure<T_2>, T, Value, U, V>>
        + ConstructWithDomain<MapImpl<ArbitraryJsonPrimitiveClosure<T_2>, T, Value, U, V>>,
    T: rt::Destroy + NewWithZone<*mut T, (), false, (), (), false>,
    unique_ptr<
        DomainModel<MapImpl<ArbitraryJsonPrimitiveClosure<T_2>, T, Value, U, V>, Value>,
        default_delete<DomainModel<MapImpl<ArbitraryJsonPrimitiveClosure<T_2>, T, Value, U, V>, Value>>,
    >: rt::Destroy,
    MapImpl<ArbitraryJsonPrimitiveClosure<T_2>, T, Value, U, V>: rt::Destroy,
    V: New<T>,
    *mut T: Arbitrary<T_2>,
{
    *ret = {
        rt::temp!(t, T);
        rt::temp!(t_2, MapImpl<ArbitraryJsonPrimitiveClosure<T_2>, T, Value, U, V>);
        map_arbitrary_json_primitive_closure::<T_2, T, U, V>(
            t_2.p(),
            ArbitraryJsonPrimitiveClosure::<T_2> { _empty: 0, _of: std::marker::PhantomData },
            {
                <*mut T as Arbitrary<T_2>>::arbitrary(t.p());
                t.live()
            },
        );
        Domain::<Value>::new::<MapImpl<ArbitraryJsonPrimitiveClosure<T_2>, T, Value, U, V>, U>(
            t_2.live() as *mut DomainBase<MapImpl<ArbitraryJsonPrimitiveClosure<T_2>, T, Value, U, V>, Value, U>
        )
    };
}

pub unsafe fn arbitrary_json_primitive_string(ret: *mut Domain<Value>) {
    *ret = {
        rt::temp!(t, ArbitraryImplString);
        rt::temp!(t_2, MapImplStringBasicString);
        map::<
            ArbitraryJsonPrimitiveClosure<string>,
            ArbitraryImplString,
            Value,
            TupleStringBasicStringI8,
            TupleStringArbitraryImplString,
            vector<Value, allocator<Value>>,
        >(t_2.p(), ArbitraryJsonPrimitiveClosure::<string> { _empty: 0, _of: std::marker::PhantomData }, {
            arbitrary_string(t.p());
            t.live()
        });
        Domain::<Value>::new::<MapImplStringBasicString, TupleStringBasicStringI8>(
            t_2.live() as *mut DomainBase<MapImplStringBasicString, Value, TupleStringBasicStringI8>
        )
    };
}

pub trait Arbitrary<T>: Sized {
    unsafe fn arbitrary(ret: Self);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryJsonPrimitiveClosure<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl ArbitraryJsonPrimitiveClosure<string> {
    #[inline]
    pub unsafe fn call(ret: *mut Value, this: *const Self, val: *const string) { construct_from_string(ret, val); }
}

impl ArbitraryJsonPrimitiveClosure<bool> {
    #[inline]
    pub unsafe fn call(ret: *mut Value, this: *const Self, val: bool) { construct_from_bool(ret, val); }
}

impl ArbitraryJsonPrimitiveClosure<f64> {
    #[inline]
    pub unsafe fn call(ret: *mut Value, this: *const Self, val: f64) { construct_from_f64_2(ret, val); }
}

rt::forward!(ArbitraryJsonPrimitiveClosure<bool> as CallWithVal<bool>: call(ret: *mut Value, this: *const Self, val: bool) = ArbitraryJsonPrimitiveClosure::<bool>::call);
rt::forward!(ArbitraryJsonPrimitiveClosure<f64> as CallWithVal<f64>: call(ret: *mut Value, this: *const Self, val: f64) = ArbitraryJsonPrimitiveClosure::<f64>::call);

pub unsafe fn leaf_json(ret: *mut Domain<Value>) {
    *ret = {
        rt::temp!(t, Domain<Value>);
        rt::temp!(t_2, Domain<Value>);
        rt::temp!(t_3, Domain<Value>);
        rt::temp!(t_4, Domain<Value>);
        rt::temp!(t_5, OneOfImplValue);
        one_of_value(
            t_5.p(),
            {
                just_json_null_ptr(t.p());
                t.live()
            },
            {
                arbitrary_json_primitive::<ArbitraryImplBool, bool, TupleBool, TupleBoolArbitraryImpl>(t_2.p());
                t_2.live()
            },
            {
                arbitrary_json_primitive::<ArbitraryImplF64, f64, TupleF64, TupleF64ArbitraryImpl>(t_3.p());
                t_3.live()
            },
            {
                arbitrary_json_primitive_string(t_4.p());
                t_4.live()
            },
        );
        Domain::<Value>::new::<OneOfImplValue, VariantCopyableAny>(
            t_5.live() as *mut DomainBase<OneOfImplValue, Value, VariantCopyableAny>
        )
    };
}

pub unsafe fn arbitrary_json(ret: *mut Domain<Value>) {
    rt::scoped!(DomainBuilder, builder = DomainBuilder::new());
    rt::object!(Domain<Value>, leaf_domain = leaf_json());
    rt::local!(json_array, SequenceContainerOfImplValue);
    {
        rt::temp!(t, Domain<Value>);
        DomainBuilder::get(t.p(), &raw mut builder, string_view::of(c"json"));
        container_of_vector_domain::<Value>(json_array, t.live());
    }
    let _json_array = rt::guard(json_array);
    rt::local!(array_domain, MapImplValueVector);
    {
        rt::temp!(t, SequenceContainerOfImplValue);
        map_fn::<
            vector<Value, allocator<Value>>,
            SequenceContainerOfImplValue,
            CopyableAny,
            TupleVector<SequenceContainerOfImplValue>,
        >(array_domain, Some(to_json_array), {
            SequenceContainerOfImplValue::construct_copy(t.p(), json_array);
            t.live()
        });
    }
    let _array_domain = rt::guard(array_domain);
    rt::local!(json_object, AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>);
    {
        rt::temp!(t, ArbitraryImplString);
        rt::temp!(t_2, Domain<Value>);
        arbitrary_string(t.p());
        map_of(json_object, t.live(), {
            DomainBuilder::get(t_2.p(), &raw mut builder, string_view::of(c"json"));
            t_2.live()
        });
    }
    let _json_object = rt::guard(json_object);
    rt::local!(object_domain, MapImplStringMap);
    {
        rt::temp!(t, AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>);
        map_fn::<
            MapValueString,
            AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>,
            TupleStringBasicStringCopyableAny,
            TupleStringMap,
        >(object_domain, Some(to_json_object), {
            <AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>::construct_copy(
                t.p(),
                json_object,
            );
            t.live()
        });
    }
    let _object_domain = rt::guard(object_domain);
    {
        rt::temp!(t, Domain<Value>);
        rt::temp!(t_2, MapImplValueVector);
        rt::temp!(t_3, MapImplStringMap);
        rt::temp!(t_4, OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>);
        rt::temp!(t_5, Domain<Value>);
        DomainBuilder::set(&raw mut builder, string_view::of(c"json"), {
            one_of_fn(
                t_4.p(),
                {
                    Domain::<Value>::construct_copy_2(t.p(), leaf_domain);
                    t.live()
                },
                {
                    MapImplValueVector::construct_copy_fn(t_2.p(), array_domain);
                    t_2.live()
                },
                {
                    MapImplStringMap::construct_copy_fn(t_3.p(), object_domain);
                    t_3.live()
                },
            );
            *t_5.p() = Domain::<Value>::new::<
                OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>,
                variant<TraitsString, CopyConstructorStringTuple>,
            >(t_4.live() as *mut DomainBaseValueDomain);
            t_5.live()
        });
    }
    DomainBuilder::finalize(ret, &raw mut builder, string_view::of(c"json"));
}

impl JSONTest {
    // Fuzz tests.

    pub unsafe fn parse_valid_json_p(this: *mut Self, input: *const string) {
        let mut source = Local::<String>::new();
        if !MaybeLocal::<String>::to_local(
            &String::new_from_utf8(
                (*this).isolate,
                string::c_str(input),
                NewStringType::Normal,
                string::size(input) as i32,
            ),
            &raw mut source,
        ) {
            return;
        }
        JSON::parse((*this).context, source, OptionalScriptOrigin::from_nullopt_t(NULLOPT)).is_empty();
        Isolate::request_garbage_collection_for_testing((*this).isolate, GarbageCollectionType::FullGarbageCollection);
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
        *RegistrationToken::assign::<
            JSONTest,
            RegistrationWithDomainsBase<TupleStringBasicStringI8>,
            TupleStringBasicStringI8,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(&mut RegistrationToken { _empty: 0 }, {
            RegistrationDefaultRegistrationBase::<JSONTest, rt::MemberFn, DefaultRegistrationBase1<string>>::with_domains_move_fn(t_7.p(), {
                get_registration_with_fixture::<JSONTest, DefaultRegistrationBase1<string>>(t_2.p(), {
                    *t.p() = string::with_s(c"JSONTest".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                }, {
                    *t_5.p() = string::with_s(c"ParseValidJsonP".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                }, {
                    *t_6.p() = string::with_s(c"../../test/unittests/json/json-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 105, rt::MemberFn::new(JSONTest::parse_valid_json_p as unsafe fn(*mut JSONTest, *const string)));
                t_2.live()
            }, {
                domain_core::map_fn(t_3.p(), Some(to_json_string), {
                    arbitrary_json(t_4.p());
                    t_4.live()
                });
                t_3.live()
            });
            t_7.live()
        })
    };
}
