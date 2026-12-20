// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/json/json-unittest.cc

use crate::imports::{
    Json_ctor_Value_ref_e9d08, Json_ctor_ec907, Json_ctor_f64, Json_ctor_string_ref, Json_op_assign_Value_ref_03fea,
    append_Value_ref, ctor_ValueType, ctor_bool, op_index_string_ref, writeString,
};
use crate::include::v8_context::{Context, Context_Scope};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{Isolate, Isolate_Scope};
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_primitive::{String_, new_string_type};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_ScriptOrigin_1};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_const_iterator_6732};
use crate::lib::__utility::pair::pair_const_string_Value;
use crate::lib::__vector::vector::__Cr_vector_Value_e452e;
use crate::lib::json::value::{Value, arrayValue, nullValue, objectValue};
use crate::lib::json::writer::{StreamWriterBuilder, StreamWriter_Factory};
use crate::lib::map::{__Cr_op_ne_T_T_02a41, __map_const_iterator, map_string_Value};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::opaque::__value_type_string_Value;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::test_::unittests::test_utils::{TestWithIsolate, WithContextMixin, WithDefaultPlatformMixin};
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    Arbitrary_bool, Arbitrary_f64, Arbitrary_string, ContainerOf_vector_Value_Domain_Value, DomainBuilder, Just_Value,
    MapOf_b569, Map_Lambda_ArbitraryImpl_bool, Map_Lambda_ArbitraryImpl_f64, Map_Lambda_ArbitraryImpl_string,
    Map_fn_0f0b, Map_fn_87f1, Map_fn_Domain_Value, OneOf_Domain_Value_4686, OneOf_Domain_Value_8c65,
};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapter_TestWithContext_c75b, GoogleTestFixtureAdapter_TestWithContext_c75b_vtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::AggregateOfImpl_22b7;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl_bool, ArbitraryImpl_f64, ArbitraryImpl_string,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, SequenceContainerOfImpl_vector_Value_Domain_Value,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase_0b2a, DomainBase_1879, DomainBase_2914, DomainBase_5e44, DomainBase_bd3e, DomainBase_d061,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::TypedDomainConcept;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl_Lambda_ArbitraryImpl_bool, MapImpl_Lambda_ArbitraryImpl_f64, MapImpl_Lambda_ArbitraryImpl_string,
    MapImpl_fn_9d1d, MapImpl_fn_Domain_Value, MapImpl_fn_fb3d,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImpl_Domain_Value_48b3, OneOfImpl_Domain_Value_566e,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixture_vtable};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    GetRegistrationWithFixture, Registration_JSONTest_member_0a94, Registration_JSONTest_member_1aff,
    internal_DefaultRegistrationBase_47789,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, Test_Setup_should_be_spelled_SetUp};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONTest {
    pub base_TestWithContext: WithContextMixin<TestWithIsolate>,
    pub context_: Local<Context>,
    pub isolate_: *mut Isolate,
    pub base_PerFuzzTestFixture: PerFuzzTestFixture,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONTest_vtable {
    pub destroy: unsafe fn(*mut JSONTest),
    pub delete: unsafe fn(*mut JSONTest),
    pub SetUp: unsafe fn(*mut JSONTest),
    pub TearDown: unsafe fn(*mut JSONTest),
    pub TestBody: unsafe fn(*mut JSONTest),
    pub Setup: unsafe fn(*mut JSONTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSONTest_VTABLE: rt::Const<(rt::VTableOf<JSONTest_vtable, 1>, rt::VTableOf<PerFuzzTestFixture_vtable, 3>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [offset_of!(JSONTest, base_PerFuzzTestFixture) as isize],
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: JSONTest_vtable {
                destroy: JSONTest::dtor,
                delete: |p0| unsafe {
                    JSONTest::dtor(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                SetUp: |p0| unsafe {
                    GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp(
                        p0 as *mut GoogleTestFixtureAdapter_TestWithContext_c75b,
                    )
                },
                TearDown: |p0| unsafe {
                    GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown(
                        p0 as *mut GoogleTestFixtureAdapter_TestWithContext_c75b,
                    )
                },
                TestBody: |p0| unsafe {
                    GoogleTestFixtureAdapter_TestWithContext_c75b::TestBody(
                        p0 as *mut GoogleTestFixtureAdapter_TestWithContext_c75b,
                    )
                },
                Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            },
        },
        rt::VTableOf {
            offsets: [
                -(offset_of!(JSONTest, base_PerFuzzTestFixture) as isize),
                -(offset_of!(JSONTest, base_PerFuzzTestFixture) as isize),
                -(offset_of!(JSONTest, base_PerFuzzTestFixture) as isize),
            ],
            offset_to_top: -(offset_of!(JSONTest, base_PerFuzzTestFixture) as isize),
            type_info: std::ptr::null(),
            slots: PerFuzzTestFixture_vtable {
                destroy: |p0| unsafe {
                    JSONTest::dtor((p0 as *mut u8).sub(offset_of!(JSONTest, base_PerFuzzTestFixture)) as *mut JSONTest)
                },
                delete: |p0| unsafe {
                    JSONTest::dtor((p0 as *mut u8).sub(offset_of!(JSONTest, base_PerFuzzTestFixture)) as *mut JSONTest);
                    rt::operator_delete(
                        (p0 as *mut u8).sub(offset_of!(JSONTest, base_PerFuzzTestFixture)) as *mut rt::c_void
                    );
                },
                SetUp: |p0| unsafe {
                    GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp(
                        (p0 as *mut u8).sub(104) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                    )
                },
                TearDown: |p0| unsafe {
                    GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown(
                        (p0 as *mut u8).sub(104) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                    )
                },
            },
        },
    ));

static JSONTest_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapter_TestWithContext_c75b_vtable, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [104],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapter_TestWithContext_c75b_vtable {
            destroy: GoogleTestFixtureAdapter_TestWithContext_c75b::dtor,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp,
            TearDown: GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown,
            TestBody: GoogleTestFixtureAdapter_TestWithContext_c75b::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTableOf {
        offsets: [-104, -104, -104],
        offset_to_top: -104,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::dtor(
                    (p0 as *mut u8).sub(104) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::dtor(
                    (p0 as *mut u8).sub(104) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                );
                rt::operator_delete((p0 as *mut u8).sub(104) as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::SetUp(
                    (p0 as *mut u8).sub(104) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithContext_c75b::TearDown(
                    (p0 as *mut u8).sub(104) as *mut GoogleTestFixtureAdapter_TestWithContext_c75b
                )
            },
        },
    },
));
pub static JSONTest_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    &raw const JSONTest_VTABLE.0.0.slots as *const rt::Table,
    &raw const JSONTest_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const JSONTest_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const JSONTest_VTABLE.0.1.slots as *const rt::Table,
]);

impl JSONTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *((this as *mut u8).add(offset_of!(Self, base_PerFuzzTestFixture)) as *mut PerFuzzTestFixture) =
            PerFuzzTestFixture::new();
        Self::ctor_base(this, JSONTest_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapter_TestWithContext_c75b::ctor_base(
            this as *mut GoogleTestFixtureAdapter_TestWithContext_c75b,
            vtt.add(1),
        );
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        (*this).context_ = WithContextMixin::<TestWithIsolate>::context::<WithDefaultPlatformMixin<Test>>(
            this as *const WithContextMixin<TestWithIsolate>,
        );
        (*this).isolate_ = TestWithIsolate::isolate(this as *const TestWithIsolate);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).expose_gc, true);
        let _isolate_scope = rt::scoped(Isolate_Scope::new((*this).isolate_));
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, (*this).context_);
        let _context_scope = rt::guard(context_scope);
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, (*this).isolate_);
        let _try_catch = rt::guard(try_catch);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, JSONTest_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::dtor(
            (this as *mut u8).add(offset_of!(Self, base_PerFuzzTestFixture)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapter_TestWithContext_c75b::dtor_base(
            this as *mut GoogleTestFixtureAdapter_TestWithContext_c75b,
            vtt.add(1),
        );
    }
}

// Utilities to construct and transform json values.

pub unsafe fn ToJsonArray(ret: *mut Value, vec: *const __Cr_vector_Value_e452e) {
    ctor_ValueType(ret, arrayValue);
    let _result = rt::guard(ret);
    let mut begin_1 = __Cr_vector_Value_e452e::begin_const(vec);
    let end_1 = __Cr_vector_Value_e452e::end_const(vec);
    while !__Cr_op_eq_T_T_1f82b::<Value>(begin_1, end_1) {
        {
            rt::local!(elem, Value);
            Json_ctor_Value_ref_e9d08(elem, begin_1.op_deref());
            let _elem = rt::guard(elem);
            append_Value_ref(ret, elem);
        }
        __wrap_iter::<*const Value>::__Cr_op_inc_9f5ff(&raw mut begin_1);
    }
    core::mem::forget(_result);
}

pub unsafe fn ToJsonObject(ret: *mut Value, map: *const map_string_Value) {
    ctor_ValueType(ret, objectValue);
    let _result = rt::guard(ret);
    let mut begin_1 = map_string_Value::begin_const::<
        __Cr___tree_node_c55ed<__value_type_string_Value, pair_const_string_Value>,
    >(map);
    let end_1 =
        map_string_Value::end_const::<__Cr___tree_node_c55ed<__value_type_string_Value, pair_const_string_Value>>(map);
    while __Cr_op_ne_T_T_02a41::<
        basic_string<i8>,
        Value,
        __Cr___tree_node_c55ed<__value_type_string_Value, pair_const_string_Value>,
    >(begin_1, end_1)
    {
        let parts = __map_const_iterator::<__tree_const_iterator_6732>::__Cr_op_deref_const_ff0ab(&raw const begin_1);
        let key = &raw const (*parts).first;
        let val = &raw const (*parts).second;
        Json_op_assign_Value_ref_03fea(op_index_string_ref(ret, key), val);
        __map_const_iterator::<__tree_const_iterator_6732>::op_inc(&raw mut begin_1);
    }
    core::mem::forget(_result);
}

pub unsafe fn ToJsonString(ret: *mut basic_string<i8>, val: *const Value) {
    rt::local!(wbuilder, StreamWriterBuilder);
    Json_ctor_ec907(wbuilder);
    let _wbuilder = rt::guard(wbuilder);
    writeString(ret, wbuilder as *const StreamWriter_Factory, val);
}

// FuzzTest domain construction.

pub unsafe fn JustJsonNullPtr(ret: *mut Domain<Value>) {
    *ret = {
        rt::temp!(t_2, Value);
        rt::temp!(t_1, ElementOfImpl<Value>);
        Just_Value(t_1.p(), {
            ctor_ValueType(t_2.p(), nullValue);
            t_2.live()
        });
        Domain::<Value>::new_fe8e(t_1.live() as *mut DomainBase_d061)
    };
}

pub unsafe fn ArbitraryJsonPrimitive_bool(ret: *mut Domain<Value>) {
    *ret = {
        rt::temp!(t_2, ArbitraryImpl_bool);
        rt::temp!(t_1, MapImpl_Lambda_ArbitraryImpl_bool);
        Map_Lambda_ArbitraryImpl_bool(
            t_1.p(),
            ArbitraryJsonPrimitive_Lambda::<bool> { _empty: 0, _of: std::marker::PhantomData },
            {
                Arbitrary_bool(t_2.p());
                t_2.live()
            },
        );
        Domain::<Value>::new_b506(t_1.live() as *mut DomainBase_2914)
    };
}

pub unsafe fn ArbitraryJsonPrimitive_f64(ret: *mut Domain<Value>) {
    *ret = {
        rt::temp!(t_2, ArbitraryImpl_f64);
        rt::temp!(t_1, MapImpl_Lambda_ArbitraryImpl_f64);
        Map_Lambda_ArbitraryImpl_f64(
            t_1.p(),
            ArbitraryJsonPrimitive_Lambda::<f64> { _empty: 0, _of: std::marker::PhantomData },
            {
                Arbitrary_f64(t_2.p());
                t_2.live()
            },
        );
        Domain::<Value>::new_d6ff(t_1.live() as *mut DomainBase_0b2a)
    };
}

pub unsafe fn ArbitraryJsonPrimitive_string(ret: *mut Domain<Value>) {
    *ret = {
        rt::temp!(t_2, ArbitraryImpl_string);
        rt::temp!(t_1, MapImpl_Lambda_ArbitraryImpl_string);
        Map_Lambda_ArbitraryImpl_string(
            t_1.p(),
            ArbitraryJsonPrimitive_Lambda::<basic_string<i8>> { _empty: 0, _of: std::marker::PhantomData },
            {
                Arbitrary_string(t_2.p());
                t_2.live()
            },
        );
        Domain::<Value>::new_3e66(t_1.live() as *mut DomainBase_1879)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryJsonPrimitive_Lambda<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl ArbitraryJsonPrimitive_Lambda<basic_string<i8>> {
    #[inline]
    pub unsafe fn call_string_ref(ret: *mut Value, this: *const Self, val: *const basic_string<i8>) {
        Json_ctor_string_ref(ret, val);
    }
}

impl ArbitraryJsonPrimitive_Lambda<bool> {
    #[inline]
    pub unsafe fn call_bool_ref(ret: *mut Value, this: *const Self, val: bool) { ctor_bool(ret, val); }
}

impl ArbitraryJsonPrimitive_Lambda<f64> {
    #[inline]
    pub unsafe fn call(ret: *mut Value, this: *const Self, val: f64) { Json_ctor_f64(ret, val); }
}

pub unsafe fn LeafJson(ret: *mut Domain<Value>) {
    *ret = {
        rt::temp!(t_2, Domain<Value>);
        rt::temp!(t_3, Domain<Value>);
        rt::temp!(t_4, Domain<Value>);
        rt::temp!(t_5, Domain<Value>);
        rt::temp!(t_1, OneOfImpl_Domain_Value_566e);
        OneOf_Domain_Value_8c65(
            t_1.p(),
            {
                JustJsonNullPtr(t_2.p());
                t_2.live()
            },
            {
                ArbitraryJsonPrimitive_bool(t_3.p());
                t_3.live()
            },
            {
                ArbitraryJsonPrimitive_f64(t_4.p());
                t_4.live()
            },
            {
                ArbitraryJsonPrimitive_string(t_5.p());
                t_5.live()
            },
        );
        Domain::<Value>::new_ca83(t_1.live() as *mut DomainBase_5e44)
    };
}

pub unsafe fn ArbitraryJson(ret: *mut Domain<Value>) {
    let mut builder = DomainBuilder::new();
    let _builder = rt::guard(&raw mut builder);
    rt::local!(leaf_domain, Domain<Value>);
    LeafJson(leaf_domain);
    let _leaf_domain = rt::guard(leaf_domain);
    rt::local!(json_array, SequenceContainerOfImpl_vector_Value_Domain_Value);
    {
        rt::temp!(t_1, Domain<Value>);
        DomainBuilder::Get_Value(
            t_1.p(),
            &raw mut builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"json".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        );
        ContainerOf_vector_Value_Domain_Value(json_array, t_1.live());
    }
    let _json_array = rt::guard(json_array);
    rt::local!(array_domain, MapImpl_fn_fb3d);
    {
        rt::temp!(t_2, SequenceContainerOfImpl_vector_Value_Domain_Value);
        Map_fn_87f1(array_domain, Some(ToJsonArray), {
            SequenceContainerOfImpl_vector_Value_Domain_Value::internal_ctor_SequenceContainerOfImpl_vector_Value_Domain_Val_bce2b(t_2.p(), json_array);
            t_2.live()
        });
    }
    let _array_domain = rt::guard(array_domain);
    rt::local!(json_object, AssociativeContainerOfImpl<map_string_Value, AggregateOfImpl_22b7>);
    {
        rt::temp!(t_3, ArbitraryImpl_string);
        rt::temp!(t_4, Domain<Value>);
        Arbitrary_string(t_3.p());
        MapOf_b569(json_object, t_3.live(), {
            DomainBuilder::Get_Value(
                t_4.p(),
                &raw mut builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"json".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            );
            t_4.live()
        });
    }
    let _json_object = rt::guard(json_object);
    rt::local!(object_domain, MapImpl_fn_9d1d);
    {
        rt::temp!(t_5, AssociativeContainerOfImpl<map_string_Value, AggregateOfImpl_22b7>);
        Map_fn_0f0b(object_domain, Some(ToJsonObject), {
            <AssociativeContainerOfImpl<map_string_Value, AggregateOfImpl_22b7>>::internal_ctor_AssociativeContainerOfImpl_map_string_Value_002_27ecd(t_5.p(), json_object);
            t_5.live()
        });
    }
    let _object_domain = rt::guard(object_domain);
    {
        rt::temp!(t_7, Domain<Value>);
        rt::temp!(t_8, MapImpl_fn_fb3d);
        rt::temp!(t_9, MapImpl_fn_9d1d);
        rt::temp!(t_6, OneOfImpl_Domain_Value_48b3);
        rt::temp!(t_10, Domain<Value>);
        DomainBuilder::Set_Value(
            &raw mut builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"json".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            {
                OneOf_Domain_Value_4686(
                    t_6.p(),
                    {
                        Domain::<Value>::ctor::<
                            unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef),
                            unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny),
                        >(t_7.p(), leaf_domain);
                        t_7.live()
                    },
                    {
                        MapImpl_fn_fb3d::internal_ctor_MapImpl_fn_fb3d_ref_d80e3(t_8.p(), array_domain);
                        t_8.live()
                    },
                    {
                        MapImpl_fn_9d1d::internal_ctor_MapImpl_fn_9d1d_ref_7c02c(t_9.p(), object_domain);
                        t_9.live()
                    },
                );
                *t_10.p() = Domain::<Value>::new_b4bf(t_6.live() as *mut DomainBase_bd3e);
                t_10.live()
            },
        );
    }
    DomainBuilder::Finalize_Value(
        ret,
        &raw mut builder,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"json".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    );
}

impl JSONTest {
    // Fuzz tests.

    pub unsafe fn ParseValidJsonP(this: *mut Self, input: *const basic_string<i8>) {
        let mut source = Local::<String_>::new();
        if !MaybeLocal::<String_>::v8_ToLocal_T_const_756_2b9e9(
            &String_::NewFromUtf8(
                (*this).isolate_,
                <basic_string<i8>>::__Cr_c_str_const_e0295(input),
                new_string_type::kNormal,
                <basic_string<i8>>::__Cr_size_const_a6eef(input) as i32,
            ),
            &raw mut source,
        ) {
            return;
        }
        JSON::Parse(
            (*this).context_,
            source,
            __Cr_optional_695cf::<ScriptOrigin, __optional_move_base_ScriptOrigin_1>::__Cr_new_nullopt_t_5c5bd(nullopt),
        )
        .IsEmpty();
        Isolate::RequestGarbageCollectionForTesting((*this).isolate_, Isolate::kFullGarbageCollection);
    }
}

pub static fuzztest_reg___JSONTest___ParseValidJsonP: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg___JSONTest___ParseValidJsonP() {
    _ = {
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_2, Registration_JSONTest_member_0a94);
        rt::temp!(t_7, Domain<Value>);
        rt::temp!(t_6, MapImpl_fn_Domain_Value);
        rt::temp!(t_1, Registration_JSONTest_member_1aff);
        *RegistrationToken::op_assign_9f4e(&mut RegistrationToken { _empty: 0 }, {
            Registration_JSONTest_member_0a94::WithDomains_MapImpl_fn_Domain_Value(
                t_1.p(),
                {
                    GetRegistrationWithFixture::<JSONTest, internal_DefaultRegistrationBase_47789<basic_string<i8>>>(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(t_3.p(), c"JSONTest".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_3.live()
                        },
                        {
                            <basic_string<i8>>::ctor_0(
                                t_4.p(),
                                c"ParseValidJsonP".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        {
                            <basic_string<i8>>::ctor_0(
                                t_5.p(),
                                c"../../test/unittests/json/json-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_5.live()
                        },
                        105,
                        rt::MemberFn::new(
                            JSONTest::ParseValidJsonP as unsafe fn(*mut JSONTest, *const basic_string<i8>),
                        ),
                    );
                    t_2.live()
                },
                {
                    Map_fn_Domain_Value(t_6.p(), Some(ToJsonString), {
                        ArbitraryJson(t_7.p());
                        t_7.live()
                    });
                    t_6.live()
                },
            );
            t_1.live()
        })
    };
}
