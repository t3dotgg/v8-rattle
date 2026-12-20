// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/json/json-unittest.cc

use crate::imports::{
    Json_ctor_Value_ref_e9d08, Json_ctor_ec907, Json_ctor_f64, Json_ctor_string_ref, Json_op_assign_Value_ref_03fea,
    append_Value_ref, ctor_ValueType, ctor_bool, op_index_string_ref, writeString,
};
use crate::include::v8_context::Context_Scope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{Isolate, Isolate_Scope};
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{HandleScope, Local_Context, Local_String_, MaybeLocal_String_};
use crate::include::v8_primitive::{String_, new_string_type};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::json::value::{Value, arrayValue, nullValue, objectValue};
use crate::lib::json::writer::StreamWriterBuilder;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__optional::optional::optional_ScriptOrigin;
use crate::src::flags::flags::{FlagValue_bool, v8_flags};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_Value_ptr, op_eq___wrap_iter_const_Value_ptr_ref,
};
use crate::test_::unittests::copies::lib::__utility::pair::{
    get_0_const_string_Value, get_1_const_string_Value, pair_const_string_Value,
};
use crate::test_::unittests::copies::lib::__vector::vector::__Cr_vector_Value_e452e;
use crate::test_::unittests::copies::lib::map::{
    __map_const_iterator_7e62, map_string_Value, op_ne___map_const_iterator_7e62_ref,
};
use crate::test_::unittests::test_utils::{TestWithContext, v8_TestWithIsolate};
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    Arbitrary_bool, Arbitrary_f64, Arbitrary_string, ContainerOf_vector_Value_Domain_Value, DomainBuilder, Just_Value,
    MapOf_b569, Map_Lambda_ArbitraryImpl_bool, Map_Lambda_ArbitraryImpl_f64, Map_Lambda_ArbitraryImpl_string,
    Map_fn_0f0b, Map_fn_87f1, Map_fn_Domain_Value, OneOf_Domain_Value_4686, OneOf_Domain_Value_8c65,
};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapter_TestWithContext_c75b, GoogleTestFixtureAdapter_TestWithContext_c75b_vtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl_bool, ArbitraryImpl_f64, ArbitraryImpl_string,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl_map_string_Value_0029, SequenceContainerOfImpl_vector_Value_Domain_Value,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain_Value;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase_0b2a, DomainBase_1879, DomainBase_2914, DomainBase_5e44, DomainBase_bd3e, DomainBase_d061,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl_Value;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl_Lambda_ArbitraryImpl_bool, MapImpl_Lambda_ArbitraryImpl_f64, MapImpl_Lambda_ArbitraryImpl_string,
    MapImpl_fn_9d1d, MapImpl_fn_Domain_Value, MapImpl_fn_fb3d,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImpl_Domain_Value_48b3, OneOfImpl_Domain_Value_566e,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixture_vtable};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    GetRegistrationWithFixture_JSONTest_member, Registration_JSONTest_member_0a94, Registration_JSONTest_member_1aff,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, Test_Setup_should_be_spelled_SetUp};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONTest {
    pub base_TestWithContext: TestWithContext,
    pub context_: Local_Context,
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
            offsets: [104],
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
            offsets: [-104, -104, -104],
            offset_to_top: -104,
            type_info: std::ptr::null(),
            slots: PerFuzzTestFixture_vtable {
                destroy: |p0| unsafe { JSONTest::dtor((p0 as *mut u8).sub(104) as *mut JSONTest) },
                delete: |p0| unsafe {
                    JSONTest::dtor((p0 as *mut u8).sub(104) as *mut JSONTest);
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
        *((this as *mut u8).add(104) as *mut PerFuzzTestFixture) = PerFuzzTestFixture::new();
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
        (*this).context_ = TestWithContext::context(this as *const TestWithContext);
        (*this).isolate_ = v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).expose_gc, true);
        let _isolate_scope = rt::scoped(Isolate_Scope::new((*this).isolate_));
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, (*this).context_);
        let _context_scope = rt::guard(&raw mut context_scope);
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, (*this).isolate_);
        let _try_catch = rt::guard(&raw mut try_catch);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, JSONTest_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::dtor((this as *mut u8).add(104) as *mut PerFuzzTestFixture);
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapter_TestWithContext_c75b::dtor_base(
            this as *mut GoogleTestFixtureAdapter_TestWithContext_c75b,
            vtt.add(1),
        );
    }
}

pub unsafe fn ToJsonArray(ret: *mut Value, vec: *const __Cr_vector_Value_e452e) {
    ctor_ValueType(ret, arrayValue);
    let _result = rt::guard(ret);
    let mut begin_1 = __Cr_vector_Value_e452e::begin_const(vec);
    let end_1 = __Cr_vector_Value_e452e::end_const(vec);
    while !op_eq___wrap_iter_const_Value_ptr_ref(begin_1, end_1) {
        {
            let mut elem = rt::room!(Value);
            Json_ctor_Value_ref_e9d08(&raw mut elem, begin_1.op_deref());
            let _elem = rt::guard(&raw mut elem);
            append_Value_ref(ret, &raw const elem);
        }
        __wrap_iter_const_Value_ptr::op_inc(&raw mut begin_1);
    }
    _result.forget();
}

pub unsafe fn ToJsonObject(ret: *mut Value, map: *const map_string_Value) {
    ctor_ValueType(ret, objectValue);
    let _result = rt::guard(ret);
    let mut begin_1 = map_string_Value::begin(map);
    let end_1 = map_string_Value::end_const(map);
    while op_ne___map_const_iterator_7e62_ref(begin_1, end_1) {
        let parts: *const pair_const_string_Value = __map_const_iterator_7e62::op_deref(&raw const begin_1);
        let key: *const string = get_0_const_string_Value(parts);
        let val: *const Value = get_1_const_string_Value(parts);
        Json_op_assign_Value_ref_03fea(op_index_string_ref(ret, key), val);
        __map_const_iterator_7e62::op_inc(&raw mut begin_1);
    }
    _result.forget();
}

pub unsafe fn ToJsonString(ret: *mut string, val: *const Value) {
    let mut wbuilder = rt::room!(StreamWriterBuilder);
    Json_ctor_ec907(&raw mut wbuilder);
    let _wbuilder = rt::guard(&raw mut wbuilder);
    writeString(ret, &raw const wbuilder.base, val);
}

pub unsafe fn JustJsonNullPtr(ret: *mut Domain_Value) {
    *ret = {
        rt::temp!(t_2, Value);
        rt::large_temp!(t_1, ElementOfImpl_Value);
        Just_Value(t_1.p(), {
            ctor_ValueType(t_2.p(), nullValue);
            t_2.live()
        });
        Domain_Value::new_fe8e(t_1.live() as *mut DomainBase_d061)
    };
}

pub unsafe fn ArbitraryJsonPrimitive_bool(ret: *mut Domain_Value) {
    *ret = {
        rt::large_temp!(t_2, ArbitraryImpl_bool);
        rt::large_temp!(t_1, MapImpl_Lambda_ArbitraryImpl_bool);
        Map_Lambda_ArbitraryImpl_bool(t_1.p(), ArbitraryJsonPrimitive_bool_Lambda { _empty: 0 }, {
            Arbitrary_bool(t_2.p());
            t_2.live()
        });
        Domain_Value::new_b506(t_1.live() as *mut DomainBase_2914)
    };
}

pub unsafe fn ArbitraryJsonPrimitive_f64(ret: *mut Domain_Value) {
    *ret = {
        rt::large_temp!(t_2, ArbitraryImpl_f64);
        rt::large_temp!(t_1, MapImpl_Lambda_ArbitraryImpl_f64);
        Map_Lambda_ArbitraryImpl_f64(t_1.p(), ArbitraryJsonPrimitive_f64_Lambda { _empty: 0 }, {
            Arbitrary_f64(t_2.p());
            t_2.live()
        });
        Domain_Value::new_d6ff(t_1.live() as *mut DomainBase_0b2a)
    };
}

pub unsafe fn ArbitraryJsonPrimitive_string(ret: *mut Domain_Value) {
    *ret = {
        rt::large_temp!(t_2, ArbitraryImpl_string);
        rt::large_temp!(t_1, MapImpl_Lambda_ArbitraryImpl_string);
        Map_Lambda_ArbitraryImpl_string(t_1.p(), ArbitraryJsonPrimitive_string_Lambda { _empty: 0 }, {
            Arbitrary_string(t_2.p());
            t_2.live()
        });
        Domain_Value::new_3e66(t_1.live() as *mut DomainBase_1879)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryJsonPrimitive_string_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryJsonPrimitive_bool_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryJsonPrimitive_f64_Lambda {
    pub _empty: u8,
}

impl ArbitraryJsonPrimitive_string_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut Value, this: *const Self, val: *const string) { Json_ctor_string_ref(ret, val); }
}

impl ArbitraryJsonPrimitive_bool_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut Value, this: *const Self, val: bool) { ctor_bool(ret, val); }
}

impl ArbitraryJsonPrimitive_f64_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut Value, this: *const Self, val: f64) { Json_ctor_f64(ret, val); }
}

pub unsafe fn LeafJson(ret: *mut Domain_Value) {
    *ret = {
        rt::temp!(t_2, Domain_Value);
        rt::temp!(t_3, Domain_Value);
        rt::temp!(t_4, Domain_Value);
        rt::temp!(t_5, Domain_Value);
        rt::large_temp!(t_1, OneOfImpl_Domain_Value_566e);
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
        Domain_Value::new_ca83(t_1.live() as *mut DomainBase_5e44)
    };
}

pub unsafe fn ArbitraryJson(ret: *mut Domain_Value) {
    let mut builder = DomainBuilder::new();
    let _builder = rt::guard(&raw mut builder);
    let mut leaf_domain = rt::room!(Domain_Value);
    LeafJson(&raw mut leaf_domain);
    let _leaf_domain = rt::guard(&raw mut leaf_domain);
    rt::large!(json_array, SequenceContainerOfImpl_vector_Value_Domain_Value);
    {
        rt::temp!(t_1, Domain_Value);
        DomainBuilder::Get_Value(t_1.p(), &raw mut builder, string_view { __data_: c"json".as_ptr(), __size_: 4 });
        ContainerOf_vector_Value_Domain_Value(json_array, t_1.live());
    }
    let _json_array = rt::guard(json_array);
    rt::large!(array_domain, MapImpl_fn_fb3d);
    {
        rt::large_temp!(t_2, SequenceContainerOfImpl_vector_Value_Domain_Value);
        Map_fn_87f1(array_domain, Some(ToJsonArray), {
            SequenceContainerOfImpl_vector_Value_Domain_Value::internal_ctor_SequenceContainerOfImpl_vector_Value_Domain_Val_bce2b(t_2.p(), json_array);
            t_2.live()
        });
    }
    let _array_domain = rt::guard(array_domain);
    rt::large!(json_object, AssociativeContainerOfImpl_map_string_Value_0029);
    {
        rt::large_temp!(t_3, ArbitraryImpl_string);
        rt::temp!(t_4, Domain_Value);
        Arbitrary_string(t_3.p());
        MapOf_b569(json_object, t_3.live(), {
            DomainBuilder::Get_Value(t_4.p(), &raw mut builder, string_view { __data_: c"json".as_ptr(), __size_: 4 });
            t_4.live()
        });
    }
    let _json_object = rt::guard(json_object);
    rt::large!(object_domain, MapImpl_fn_9d1d);
    {
        rt::large_temp!(t_5, AssociativeContainerOfImpl_map_string_Value_0029);
        Map_fn_0f0b(object_domain, Some(ToJsonObject), {
            AssociativeContainerOfImpl_map_string_Value_0029::internal_ctor_AssociativeContainerOfImpl_map_string_Value_002_27ecd(t_5.p(), json_object);
            t_5.live()
        });
    }
    let _object_domain = rt::guard(object_domain);
    {
        rt::temp!(t_7, Domain_Value);
        rt::large_temp!(t_8, MapImpl_fn_fb3d);
        rt::large_temp!(t_9, MapImpl_fn_9d1d);
        rt::large_temp!(t_6, OneOfImpl_Domain_Value_48b3);
        rt::temp!(t_10, Domain_Value);
        DomainBuilder::Set_Value(&raw mut builder, string_view { __data_: c"json".as_ptr(), __size_: 4 }, {
            OneOf_Domain_Value_4686(
                t_6.p(),
                {
                    Domain_Value::ctor(t_7.p(), &raw const leaf_domain);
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
            *t_10.p() = Domain_Value::new_b4bf(t_6.live() as *mut DomainBase_bd3e);
            t_10.live()
        });
    }
    DomainBuilder::Finalize_Value(ret, &raw mut builder, string_view { __data_: c"json".as_ptr(), __size_: 4 });
}

impl JSONTest {
    pub unsafe fn ParseValidJsonP(this: *mut Self, input: *const string) {
        let mut source = Local_String_::new();
        if !MaybeLocal_String_::ToLocal_String_(
            &String_::NewFromUtf8(
                (*this).isolate_,
                string::c_str(input),
                new_string_type::kNormal,
                string::size(input) as i32,
            ),
            &raw mut source,
        ) {
            return;
        }
        JSON::Parse((*this).context_, source, optional_ScriptOrigin::new(nullopt)).IsEmpty();
        Isolate::RequestGarbageCollectionForTesting((*this).isolate_, Isolate::kFullGarbageCollection);
    }
}

pub static fuzztest_reg___JSONTest___ParseValidJsonP: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg___JSONTest___ParseValidJsonP() {
    _ = {
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        rt::temp!(t_5, string);
        rt::temp!(t_2, Registration_JSONTest_member_0a94);
        rt::temp!(t_7, Domain_Value);
        rt::large_temp!(t_6, MapImpl_fn_Domain_Value);
        rt::temp!(t_1, Registration_JSONTest_member_1aff);
        *RegistrationToken::op_assign_9f4e(&mut RegistrationToken { _empty: 0 }, {
            Registration_JSONTest_member_0a94::WithDomains_MapImpl_fn_Domain_Value(
                t_1.p(),
                {
                    GetRegistrationWithFixture_JSONTest_member(
                        t_2.p(),
                        {
                            string::ctor_0(t_3.p(), c"JSONTest".as_ptr(), rt::zeroed!(allocator_i8));
                            t_3.live()
                        },
                        {
                            string::ctor_0(t_4.p(), c"ParseValidJsonP".as_ptr(), rt::zeroed!(allocator_i8));
                            t_4.live()
                        },
                        {
                            string::ctor_0(
                                t_5.p(),
                                c"../../test/unittests/json/json-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_5.live()
                        },
                        105,
                        rt::MemberFn::new(JSONTest::ParseValidJsonP as unsafe fn(*mut JSONTest, *const string)),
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
