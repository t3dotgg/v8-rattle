// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/json/json-unittest.cc

use crate::experimental::fuzztests::modules_fuzztest::New;
use crate::experimental::redline::base::json_parser::Construct;
use crate::imports::{
    append_value, assign_value, construct_11, construct_copy_value, construct_from_bool, construct_from_f64_2,
    construct_from_string, construct_from_value_type, index_string, write_string,
};
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{GarbageCollectionType, Isolate, IsolateScope};
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_primitive::{NewStringType, String};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::json::value::{ARRAY_VALUE, NULL_VALUE, OBJECT_VALUE, Value};
use crate::lib::json::writer::{StreamWriterBuilder, StreamWriterFactory};
use crate::lib::map::{MapValueString, __map_const_iterator, ne_tree_const_iterator};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{NULLOPT, OptionalMoveBaseScriptOrigin, optional_2};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{TreeConstIteratorStringValueTypeValue, __tree_node};
use crate::lib::tuple::{TupleCopyableAnyStringBasicString, tuple};
use crate::lib::utility::PairStringBasicStringConstValue;
use crate::lib::vector::VectorValueAllocator;
use crate::opaque::ValueTypeValue;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    Arbitrary, DomainBuilder, arbitrary_string, container_of_vector_domain, just_value, map,
    map_arbitrary_json_primitive_closure, map_fn, map_fn_value, map_of, one_of_fn, one_of_value,
};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapterTestWithContext, GoogleTestFixtureAdapterVtableTestWithContext,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::AggregateOfImplStringArbitraryImplStringPair;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImplBool, ArbitraryImplF64, ArbitraryImplString,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, SequenceContainerOfImplValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseArbitraryJsonPrimitiveClosureString, DomainBaseValueDomainOneOfImplFn,
    DomainBaseValueDomainOneOfImplValue, DomainBaseValueElementOfImpl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{Construct_2, DomainModel};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl, MapImplStringBasicString, MapImplStringMap, MapImplValue, MapImplValueVector,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{OneOfImplFn, OneOfImplValue};
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixtureVtable};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBase_2, RegistrationStringDefaultRegistrationBaseJSONTest,
    RegistrationStringRegistrationWithDomainsBaseJSONTest, RegistrationWithDomainsBase_4,
    get_registration_with_fixture,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestSetupShouldBeSpelledSetUp};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONTest {
    pub base_fixture: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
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
        GoogleTestFixtureAdapterTestWithContext::construct_base(
            this as *mut GoogleTestFixtureAdapterTestWithContext,
            vtt.add(1),
        );
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        (*this).context = WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::context(
            this as *const WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        (*this).isolate =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            );
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).expose_gc, true);
        let _isolate_scope = rt::scoped(IsolateScope::new((*this).isolate));
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
        rt::object!(context_scope = ContextScope::construct((*this).context));
        rt::object!(try_catch = TryCatch::construct((*this).isolate));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, JSON_TEST_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::destroy(
            (this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapterTestWithContext::destroy_base(
            this as *mut GoogleTestFixtureAdapterTestWithContext,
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
                    GoogleTestFixtureAdapterTestWithContext::set_up(p0 as *mut GoogleTestFixtureAdapterTestWithContext)
                },
                tear_down: |p0| unsafe {
                    GoogleTestFixtureAdapterTestWithContext::tear_down(
                        p0 as *mut GoogleTestFixtureAdapterTestWithContext,
                    )
                },
                test_body: |p0| unsafe {
                    GoogleTestFixtureAdapterTestWithContext::test_body(
                        p0 as *mut GoogleTestFixtureAdapterTestWithContext,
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
                    GoogleTestFixtureAdapterTestWithContext::set_up(
                        (p0 as *mut u8).sub(104) as *mut GoogleTestFixtureAdapterTestWithContext
                    )
                },
                tear_down: |p0| unsafe {
                    GoogleTestFixtureAdapterTestWithContext::tear_down(
                        (p0 as *mut u8).sub(104) as *mut GoogleTestFixtureAdapterTestWithContext
                    )
                },
            },
        },
    ));

static JSON_TEST_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtableTestWithContext, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [104],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapterVtableTestWithContext {
            destroy: GoogleTestFixtureAdapterTestWithContext::destroy,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: GoogleTestFixtureAdapterTestWithContext::set_up,
            tear_down: GoogleTestFixtureAdapterTestWithContext::tear_down,
            test_body: GoogleTestFixtureAdapterTestWithContext::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [-104, -104, -104],
        offset_to_top: -104,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::destroy(
                    (p0 as *mut u8).sub(104) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::destroy(
                    (p0 as *mut u8).sub(104) as *mut GoogleTestFixtureAdapterTestWithContext
                );
                rt::operator_delete((p0 as *mut u8).sub(104) as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::set_up(
                    (p0 as *mut u8).sub(104) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterTestWithContext::tear_down(
                    (p0 as *mut u8).sub(104) as *mut GoogleTestFixtureAdapterTestWithContext
                )
            },
        },
    },
));
pub static JSON_TEST_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    &raw const JSON_TEST_VTABLE.0.0.slots as *const rt::Table,
    &raw const JSON_TEST_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const JSON_TEST_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const JSON_TEST_VTABLE.0.1.slots as *const rt::Table,
]);

impl Construct for JSONTest {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { JSONTest::construct(this) }
}

// Utilities to construct and transform json values.

pub unsafe fn to_json_array(ret: *mut Value, vec: *const VectorValueAllocator) {
    construct_from_value_type(ret, ARRAY_VALUE);
    let _result = rt::guard(ret);
    let mut begin = VectorValueAllocator::begin_const(vec);
    let end = VectorValueAllocator::end_const(vec);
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
    let mut begin = MapValueString::begin_const(map);
    let end = MapValueString::end_const(map);
    while ne_tree_const_iterator::<basic_string<i8>, Value, __tree_node<ValueTypeValue, PairStringBasicStringConstValue>>(
        begin, end,
    ) {
        let parts = __map_const_iterator::<TreeConstIteratorStringValueTypeValue>::deref(&raw const begin);
        let key = &raw const (*parts).first;
        let val = &raw const (*parts).second;
        assign_value(index_string(ret, key), val);
        __map_const_iterator::<TreeConstIteratorStringValueTypeValue>::inc(&raw mut begin);
    }
    core::mem::forget(_result);
}

pub unsafe fn to_json_string(ret: *mut basic_string<i8>, val: *const Value) {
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
            t_2.live() as *mut DomainBaseValueElementOfImpl
        )
    };
}

pub unsafe fn arbitrary_json_primitive<T: Copy, T_2: Copy>(ret: *mut Domain<Value>)
where
    DomainModel<MapImpl<ArbitraryJsonPrimitiveClosure<T_2>, T, Value, T_2>, Value>: rt::Destroy
        + domain_type_erasure::Construct<MapImpl<ArbitraryJsonPrimitiveClosure<T_2>, T, Value, T_2>>
        + Construct_2<MapImpl<ArbitraryJsonPrimitiveClosure<T_2>, T, Value, T_2>>,
    T: rt::Destroy + New<*mut T, false, (), (), (), false>,
    unique_ptr<
        DomainModel<MapImpl<ArbitraryJsonPrimitiveClosure<T_2>, T, Value, T_2>, Value>,
        default_delete<DomainModel<MapImpl<ArbitraryJsonPrimitiveClosure<T_2>, T, Value, T_2>, Value>>,
    >: rt::Destroy,
    MapImpl<ArbitraryJsonPrimitiveClosure<T_2>, T, Value, T_2>: rt::Destroy,
    *mut T: Arbitrary<T_2>,
{
    *ret = {
        rt::temp!(t, T);
        rt::temp!(t_2, MapImpl<ArbitraryJsonPrimitiveClosure<T_2>, T, Value, T_2>);
        map_arbitrary_json_primitive_closure::<T_2, T>(
            t_2.p(),
            ArbitraryJsonPrimitiveClosure::<T_2> { _empty: 0, _of: std::marker::PhantomData },
            {
                <*mut T as Arbitrary<T_2>>::arbitrary(t.p());
                t.live()
            },
        );
        Domain::<Value>::new::<
            DomainBase<MapImpl<ArbitraryJsonPrimitiveClosure<T_2>, T, Value, T_2>, Value, tuple<T_2>>,
            MapImpl<ArbitraryJsonPrimitiveClosure<T_2>, T, Value, T_2>,
        >(t_2.live()
            as *mut DomainBase<MapImpl<ArbitraryJsonPrimitiveClosure<T_2>, T, Value, T_2>, Value, tuple<T_2>>)
    };
}

pub unsafe fn arbitrary_json_primitive_string(ret: *mut Domain<Value>) {
    *ret = {
        rt::temp!(t, ArbitraryImplString);
        rt::temp!(t_2, MapImplStringBasicString);
        map::<
            ArbitraryJsonPrimitiveClosure<basic_string<i8>>,
            ArbitraryImplString,
            Value,
            basic_string<i8>,
            VectorValueAllocator,
        >(
            t_2.p(),
            ArbitraryJsonPrimitiveClosure::<basic_string<i8>> { _empty: 0, _of: std::marker::PhantomData },
            {
                arbitrary_string(t.p());
                t.live()
            },
        );
        Domain::<Value>::new::<DomainBaseArbitraryJsonPrimitiveClosureString, MapImplStringBasicString>(
            t_2.live() as *mut DomainBaseArbitraryJsonPrimitiveClosureString
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryJsonPrimitiveClosure<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl ArbitraryJsonPrimitiveClosure<basic_string<i8>> {
    #[inline]
    pub unsafe fn call(ret: *mut Value, this: *const Self, val: *const basic_string<i8>) {
        construct_from_string(ret, val);
    }
}

impl ArbitraryJsonPrimitiveClosure<bool> {
    #[inline]
    pub unsafe fn call(ret: *mut Value, this: *const Self, val: bool) { construct_from_bool(ret, val); }
}

impl ArbitraryJsonPrimitiveClosure<f64> {
    #[inline]
    pub unsafe fn call(ret: *mut Value, this: *const Self, val: f64) { construct_from_f64_2(ret, val); }
}

pub trait Call<T>: Sized {
    unsafe fn call(ret: *mut Value, this: *const Self, val: T);
}

impl Call<bool> for ArbitraryJsonPrimitiveClosure<bool> {
    #[inline(always)]
    unsafe fn call(ret: *mut Value, this: *const Self, val: bool) {
        ArbitraryJsonPrimitiveClosure::<bool>::call(ret, this, val)
    }
}

impl Call<f64> for ArbitraryJsonPrimitiveClosure<f64> {
    #[inline(always)]
    unsafe fn call(ret: *mut Value, this: *const Self, val: f64) {
        ArbitraryJsonPrimitiveClosure::<f64>::call(ret, this, val)
    }
}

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
                arbitrary_json_primitive::<ArbitraryImplBool, bool>(t_2.p());
                t_2.live()
            },
            {
                arbitrary_json_primitive::<ArbitraryImplF64, f64>(t_3.p());
                t_3.live()
            },
            {
                arbitrary_json_primitive_string(t_4.p());
                t_4.live()
            },
        );
        Domain::<Value>::new::<DomainBaseValueDomainOneOfImplValue, OneOfImplValue>(
            t_5.live() as *mut DomainBaseValueDomainOneOfImplValue
        )
    };
}

pub unsafe fn arbitrary_json(ret: *mut Domain<Value>) {
    rt::scoped!(DomainBuilder, builder = DomainBuilder::new());
    rt::object!(Domain<Value>, leaf_domain = leaf_json());
    rt::local!(json_array, SequenceContainerOfImplValue);
    {
        rt::temp!(t, Domain<Value>);
        DomainBuilder::get(
            t.p(),
            &raw mut builder,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"json".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        );
        container_of_vector_domain::<Value>(json_array, t.live());
    }
    let _json_array = rt::guard(json_array);
    rt::local!(array_domain, MapImplValueVector);
    {
        rt::temp!(t, SequenceContainerOfImplValue);
        map_fn::<VectorValueAllocator, SequenceContainerOfImplValue, CopyableAny>(array_domain, Some(to_json_array), {
            SequenceContainerOfImplValue::construct_copy(t.p(), json_array);
            t.live()
        });
    }
    let _array_domain = rt::guard(array_domain);
    rt::local!(json_object, AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>);
    {
        rt::temp!(t, ArbitraryImplString);
        rt::temp!(t_2, Domain<Value>);
        arbitrary_string(t.p());
        map_of(json_object, t.live(), {
            DomainBuilder::get(
                t_2.p(),
                &raw mut builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"json".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            );
            t_2.live()
        });
    }
    let _json_object = rt::guard(json_object);
    rt::local!(object_domain, MapImplStringMap);
    {
        rt::temp!(t, AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>);
        map_fn::<
            MapValueString,
            AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
            TupleCopyableAnyStringBasicString,
        >(object_domain, Some(to_json_object), {
            <AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>>::construct_copy(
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
        rt::temp!(t_4, OneOfImplFn);
        rt::temp!(t_5, Domain<Value>);
        DomainBuilder::set(
            &raw mut builder,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"json".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            {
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
                *t_5.p() = Domain::<Value>::new::<DomainBaseValueDomainOneOfImplFn, OneOfImplFn>(
                    t_4.live() as *mut DomainBaseValueDomainOneOfImplFn
                );
                t_5.live()
            },
        );
    }
    DomainBuilder::finalize(
        ret,
        &raw mut builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"json".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    );
}

impl JSONTest {
    // Fuzz tests.

    pub unsafe fn parse_valid_json_p(this: *mut Self, input: *const basic_string<i8>) {
        let mut source = Local::<String>::new();
        if !MaybeLocal::<String>::to_local(
            &String::new_from_utf8(
                (*this).isolate,
                <basic_string<i8>>::c_str(input),
                NewStringType::Normal,
                <basic_string<i8>>::size(input) as i32,
            ),
            &raw mut source,
        ) {
            return;
        }
        JSON::parse(
            (*this).context,
            source,
            optional_2::<ScriptOrigin, OptionalMoveBaseScriptOrigin>::from_nullopt_t(NULLOPT),
        )
        .is_empty();
        Isolate::request_garbage_collection_for_testing((*this).isolate, GarbageCollectionType::FullGarbageCollection);
    }
}

pub static FUZZTEST_REG_JSON_TEST_PARSE_VALID_JSON_P: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_json_test_parse_valid_json_p() {
    _ = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_2, RegistrationStringDefaultRegistrationBaseJSONTest);
        rt::temp!(t_5, Domain<Value>);
        rt::temp!(t_6, MapImplValue);
        rt::temp!(t_7, RegistrationStringRegistrationWithDomainsBaseJSONTest);
        *RegistrationToken::assign::<JSONTest, RegistrationWithDomainsBase_4<basic_string<i8>>, (), (), (), (), (), ()>(
            &mut RegistrationToken { _empty: 0 },
            {
                RegistrationStringDefaultRegistrationBaseJSONTest::with_domains_move::<MapImplValue, tuple<CopyableAny>>(
                    t_7.p(),
                    {
                        get_registration_with_fixture::<JSONTest, DefaultRegistrationBase_2<basic_string<i8>>>(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"JSONTest".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"ParseValidJsonP".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_4.p(),
                                    c"../../test/unittests/json/json-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_4.live()
                            },
                            105,
                            rt::MemberFn::new(
                                JSONTest::parse_valid_json_p as unsafe fn(*mut JSONTest, *const basic_string<i8>),
                            ),
                        );
                        t_2.live()
                    },
                    {
                        map_fn_value(t_6.p(), Some(to_json_string), {
                            arbitrary_json(t_5.p());
                            t_5.live()
                        });
                        t_6.live()
                    },
                );
                t_7.live()
            },
        )
    };
}
