// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/transitions-unittest.cc

use crate::include::v8_array_buffer::ArrayBuffer_Allocator;
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_isolate::{Isolate_CreateParams, Isolate_Scope};
use crate::include::v8_local_handle::{
    HandleScope, LocalVector_Value, Local_Context, Local_Object, Local_Value, MaybeLocal_ObjectTemplate,
    MaybeLocal_String_, MaybeLocal_Value,
};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{Null, String_, new_string_type};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
    SerializeAPIWrapperCallback, SerializeContextDataCallback, SerializeInternalFieldsCallback, SnapshotCreator,
    StartupData, snapshot_creator_function_code_handling,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::span::span_i8;
use crate::lib::string::{op_add_i8_char_traits_i8_allocator_i8_3740, string};
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::{CmpEQImpl_i32_i32, CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::strings::SNPrintF;
use crate::src::builtins::copies::src::base::logging::CmpGEImpl_u32_u32;
use crate::src::copies::base::logging::{CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref, CmpNEImpl_i32_i32};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_Allocator;
use crate::src::copies::lib::array::array_i8_64;
use crate::src::execution::isolate::{DisableEmbeddedBlobRefcounting, FreeCurrentEmbeddedBlob, Isolate};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_Map, DirectHandle_Name, DirectHandle_String_, Handle_Map, Handle_String_, direct_handle_Map,
    handle_String_,
};
use crate::src::heap::factory::Factory;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::casting::Cast_String__Name_Tagged;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::IsSmi_0_usize;
use crate::src::objects::objects::{OMIT_TRANSITION, PROPERTY_TRANSITION, SIMPLE_PROPERTY_TRANSITION};
use crate::src::objects::property_details::{
    DONT_DELETE, DONT_ENUM, NONE, PropertyAttributes, PropertyAttributesFromInt, READ_ONLY, Representation,
    property_constness, property_kind,
};
use crate::src::objects::tagged::Tagged_Name;
use crate::src::objects::transitions::{TransitionArray, TransitionsAccessor};
use crate::test_::common::flag_utils::FlagScope_bool;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_0b71_712_00b71, __Cr_unique_ptr_7471_57471, __Cr_unique_ptr_8bc6_58bc6, make_unique_0b92,
    make_unique_10ef, make_unique_2fe3, make_unique_48e3, make_unique_4a1f, make_unique_abed, make_unique_c3af,
    unique_ptr_23d7, unique_ptr_5b08, unique_ptr_5f7d, unique_ptr_654e, unique_ptr_826d, unique_ptr_c07c,
};
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_d668;
use crate::test_::unittests::copies::test_::common::flag_utils::FlagScope_usize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithNativeContext, GetTypeId_TestWithPlatform, SuiteApiResolver_TestWithNativeContext,
    SuiteApiResolver_TestWithPlatform,
};
use crate::test_::unittests::test_utils::{
    TestTransitionsAccessor, TestWithNativeContext, TestWithPlatform, v8_TestWithIsolate,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;
use crate::third_party::libc__::src::src::string::to_string_i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsTest_TransitionArray_SimpleFieldTransitions_Test {
    pub base: TestWithNativeContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsTest_TransitionArray_SimpleFieldTransitions_Test_vtable {
    pub destroy: unsafe fn(*mut TransitionsTest_TransitionArray_SimpleFieldTransitions_Test),
    pub delete: unsafe fn(*mut TransitionsTest_TransitionArray_SimpleFieldTransitions_Test),
    pub SetUp: unsafe fn(*mut TransitionsTest_TransitionArray_SimpleFieldTransitions_Test),
    pub TearDown: unsafe fn(*mut TransitionsTest_TransitionArray_SimpleFieldTransitions_Test),
    pub TestBody: unsafe fn(*mut TransitionsTest_TransitionArray_SimpleFieldTransitions_Test),
    pub Setup: unsafe fn(
        *mut TransitionsTest_TransitionArray_SimpleFieldTransitions_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TransitionsTest_TransitionArray_SimpleFieldTransitions_Test_VTABLE: rt::Const<(
    rt::VTable<TransitionsTest_TransitionArray_SimpleFieldTransitions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TransitionsTest_TransitionArray_SimpleFieldTransitions_Test_vtable {
        destroy: TransitionsTest_TransitionArray_SimpleFieldTransitions_Test::dtor,
        delete: |p0| unsafe {
            TransitionsTest_TransitionArray_SimpleFieldTransitions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TransitionsTest_TransitionArray_SimpleFieldTransitions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TransitionsTest_TransitionArray_SimpleFieldTransitions_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let name1 = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"foo".as_ptr(), __size_: 3 },
        ));
        let name2 = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"bar".as_ptr(), __size_: 3 },
        ));
        let attributes: PropertyAttributes = NONE;
        let map0 = DirectHandle_Map::new_Map(Map::Create(isolate, 0));
        let map1 = DirectHandle_Map::new_Map(
            Map::CopyWithField(
                isolate,
                map0,
                DirectHandle_Name::new_String__DirectHandle_String_(name1),
                FieldType::Any_Isolate_ptr(isolate),
                attributes,
                property_constness::kMutable,
                Representation::Tagged(),
                OMIT_TRANSITION,
            )
            .ToHandleChecked(),
        );
        let map2 = DirectHandle_Map::new_Map(
            Map::CopyWithField(
                isolate,
                map0,
                DirectHandle_Name::new_String__DirectHandle_String_(name2),
                FieldType::Any_Isolate_ptr(isolate),
                attributes,
                property_constness::kMutable,
                Representation::Tagged(),
                OMIT_TRANSITION,
            )
            .ToHandleChecked(),
        );
        rt::check!(
            IsSmi_0_usize(Map::raw_transitions(map0.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsSmi(map0->raw_transitions())"
        );
        TransitionsAccessor::Insert(
            isolate,
            map0,
            DirectHandle_Name::new_String__DirectHandle_String_(name1),
            map1,
            SIMPLE_PROPERTY_TRANSITION,
        );
        let mut transitions = TestTransitionsAccessor::new(isolate, map0);
        rt::check!(
            TestTransitionsAccessor::IsWeakRefEncoding(&raw mut transitions),
            V8_Fatal,
            c"transitions.IsWeakRefEncoding()"
        );
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(
            map1.op_deref(),
            TransitionsAccessor::SearchTransition(
                &raw mut transitions.base,
                Tagged_Name::new_String_(name1.op_deref()),
                property_kind::kData,
                attributes,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"*map1 == transitions.SearchTransition(*name1, PropertyKind::kData, attributes)");
        let _cmp = CmpEQImpl_i32_i32(1, TransitionsAccessor::NumberOfTransitions(&raw mut transitions.base));
        rt::check!(_cmp, V8_Fatal, c"1 == transitions.NumberOfTransitions()");
        let _cmp = CmpEQImpl_d668(name1.op_deref(), TransitionsAccessor::GetKey(&raw mut transitions.base, 0));
        rt::check!(_cmp, V8_Fatal, c"*name1 == transitions.GetKey(0)");
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(
            map1.op_deref(),
            TransitionsAccessor::GetTarget(&raw mut transitions.base, 0),
        );
        rt::check!(_cmp, V8_Fatal, c"*map1 == transitions.GetTarget(0)");
        TransitionsAccessor::Insert(
            isolate,
            map0,
            DirectHandle_Name::new_String__DirectHandle_String_(name2),
            map2,
            SIMPLE_PROPERTY_TRANSITION,
        );
        let mut transitions = TestTransitionsAccessor::new(isolate, map0);
        rt::check!(
            TestTransitionsAccessor::IsFullTransitionArrayEncoding(&raw mut transitions),
            V8_Fatal,
            c"transitions.IsFullTransitionArrayEncoding()"
        );
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(
            map1.op_deref(),
            TransitionsAccessor::SearchTransition(
                &raw mut transitions.base,
                Tagged_Name::new_String_(name1.op_deref()),
                property_kind::kData,
                attributes,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"*map1 == transitions.SearchTransition(*name1, PropertyKind::kData, attributes)");
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(
            map2.op_deref(),
            TransitionsAccessor::SearchTransition(
                &raw mut transitions.base,
                Tagged_Name::new_String_(name2.op_deref()),
                property_kind::kData,
                attributes,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"*map2 == transitions.SearchTransition(*name2, PropertyKind::kData, attributes)");
        let _cmp = CmpEQImpl_i32_i32(2, TransitionsAccessor::NumberOfTransitions(&raw mut transitions.base));
        rt::check!(_cmp, V8_Fatal, c"2 == transitions.NumberOfTransitions()");
        for i in 0..2i32 {
            let key = TransitionsAccessor::GetKey(&raw mut transitions.base, i);
            let target = TransitionsAccessor::GetTarget(&raw mut transitions.base, i);
            rt::check!(
                (key.base.base.op_eq_1_usize(name1.op_deref().base.base)
                    && target.base.base.op_eq_1_usize(map1.op_deref().base.base))
                    || (key.base.base.op_eq_1_usize(name2.op_deref().base.base)
                        && target.base.base.op_eq_1_usize(map2.op_deref().base.base)),
                V8_Fatal,
                c"(key == *name1 && target == *map1) || (key == *name2 && target == *map2)"
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const TransitionsTest_TransitionArray_SimpleFieldTransitions_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TransitionsTest_TransitionArray_SimpleFieldTransitions_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TransitionsTest_TransitionArray_SimpleFieldTransitions_Test_test_info_() {
    *TransitionsTest_TransitionArray_SimpleFieldTransitions_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c07c);
        string::ctor_0(t_1.p(), c"TransitionsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TransitionArray_SimpleFieldTransitions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    34,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                34,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                34,
            ),
            unique_ptr_c07c::release({
                *t_4.p() = make_unique_10ef();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TransitionsTest_TransitionArray_SimpleFieldTransitions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsTest_TransitionArray_FullFieldTransitions_Test {
    pub base: TestWithNativeContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsTest_TransitionArray_FullFieldTransitions_Test_vtable {
    pub destroy: unsafe fn(*mut TransitionsTest_TransitionArray_FullFieldTransitions_Test),
    pub delete: unsafe fn(*mut TransitionsTest_TransitionArray_FullFieldTransitions_Test),
    pub SetUp: unsafe fn(*mut TransitionsTest_TransitionArray_FullFieldTransitions_Test),
    pub TearDown: unsafe fn(*mut TransitionsTest_TransitionArray_FullFieldTransitions_Test),
    pub TestBody: unsafe fn(*mut TransitionsTest_TransitionArray_FullFieldTransitions_Test),
    pub Setup: unsafe fn(
        *mut TransitionsTest_TransitionArray_FullFieldTransitions_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TransitionsTest_TransitionArray_FullFieldTransitions_Test_VTABLE: rt::Const<(
    rt::VTable<TransitionsTest_TransitionArray_FullFieldTransitions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TransitionsTest_TransitionArray_FullFieldTransitions_Test_vtable {
        destroy: TransitionsTest_TransitionArray_FullFieldTransitions_Test::dtor,
        delete: |p0| unsafe {
            TransitionsTest_TransitionArray_FullFieldTransitions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TransitionsTest_TransitionArray_FullFieldTransitions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TransitionsTest_TransitionArray_FullFieldTransitions_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let name1 = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"foo".as_ptr(), __size_: 3 },
        ));
        let name2 = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"bar".as_ptr(), __size_: 3 },
        ));
        let attributes: PropertyAttributes = NONE;
        let map0 = DirectHandle_Map::new_Map(Map::Create(isolate, 0));
        let map1 = DirectHandle_Map::new_Map(
            Map::CopyWithField(
                isolate,
                map0,
                DirectHandle_Name::new_String__DirectHandle_String_(name1),
                FieldType::Any_Isolate_ptr(isolate),
                attributes,
                property_constness::kMutable,
                Representation::Tagged(),
                OMIT_TRANSITION,
            )
            .ToHandleChecked(),
        );
        let map2 = DirectHandle_Map::new_Map(
            Map::CopyWithField(
                isolate,
                map0,
                DirectHandle_Name::new_String__DirectHandle_String_(name2),
                FieldType::Any_Isolate_ptr(isolate),
                attributes,
                property_constness::kMutable,
                Representation::Tagged(),
                OMIT_TRANSITION,
            )
            .ToHandleChecked(),
        );
        rt::check!(
            IsSmi_0_usize(Map::raw_transitions(map0.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsSmi(map0->raw_transitions())"
        );
        TransitionsAccessor::Insert(
            isolate,
            map0,
            DirectHandle_Name::new_String__DirectHandle_String_(name1),
            map1,
            PROPERTY_TRANSITION,
        );
        let mut transitions = TestTransitionsAccessor::new(isolate, map0);
        rt::check!(
            TestTransitionsAccessor::IsFullTransitionArrayEncoding(&raw mut transitions),
            V8_Fatal,
            c"transitions.IsFullTransitionArrayEncoding()"
        );
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(
            map1.op_deref(),
            TransitionsAccessor::SearchTransition(
                &raw mut transitions.base,
                Tagged_Name::new_String_(name1.op_deref()),
                property_kind::kData,
                attributes,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"*map1 == transitions.SearchTransition(*name1, PropertyKind::kData, attributes)");
        let _cmp = CmpEQImpl_i32_i32(1, TransitionsAccessor::NumberOfTransitions(&raw mut transitions.base));
        rt::check!(_cmp, V8_Fatal, c"1 == transitions.NumberOfTransitions()");
        let _cmp = CmpEQImpl_d668(name1.op_deref(), TransitionsAccessor::GetKey(&raw mut transitions.base, 0));
        rt::check!(_cmp, V8_Fatal, c"*name1 == transitions.GetKey(0)");
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(
            map1.op_deref(),
            TransitionsAccessor::GetTarget(&raw mut transitions.base, 0),
        );
        rt::check!(_cmp, V8_Fatal, c"*map1 == transitions.GetTarget(0)");
        TransitionsAccessor::Insert(
            isolate,
            map0,
            DirectHandle_Name::new_String__DirectHandle_String_(name2),
            map2,
            PROPERTY_TRANSITION,
        );
        let mut transitions = TestTransitionsAccessor::new(isolate, map0);
        rt::check!(
            TestTransitionsAccessor::IsFullTransitionArrayEncoding(&raw mut transitions),
            V8_Fatal,
            c"transitions.IsFullTransitionArrayEncoding()"
        );
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(
            map1.op_deref(),
            TransitionsAccessor::SearchTransition(
                &raw mut transitions.base,
                Tagged_Name::new_String_(name1.op_deref()),
                property_kind::kData,
                attributes,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"*map1 == transitions.SearchTransition(*name1, PropertyKind::kData, attributes)");
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(
            map2.op_deref(),
            TransitionsAccessor::SearchTransition(
                &raw mut transitions.base,
                Tagged_Name::new_String_(name2.op_deref()),
                property_kind::kData,
                attributes,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"*map2 == transitions.SearchTransition(*name2, PropertyKind::kData, attributes)");
        let _cmp = CmpEQImpl_i32_i32(2, TransitionsAccessor::NumberOfTransitions(&raw mut transitions.base));
        rt::check!(_cmp, V8_Fatal, c"2 == transitions.NumberOfTransitions()");
        for i in 0..2i32 {
            let key = TransitionsAccessor::GetKey(&raw mut transitions.base, i);
            let target = TransitionsAccessor::GetTarget(&raw mut transitions.base, i);
            rt::check!(
                (key.base.base.op_eq_1_usize(name1.op_deref().base.base)
                    && target.base.base.op_eq_1_usize(map1.op_deref().base.base))
                    || (key.base.base.op_eq_1_usize(name2.op_deref().base.base)
                        && target.base.base.op_eq_1_usize(map2.op_deref().base.base)),
                V8_Fatal,
                c"(key == *name1 && target == *map1) || (key == *name2 && target == *map2)"
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const TransitionsTest_TransitionArray_FullFieldTransitions_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TransitionsTest_TransitionArray_FullFieldTransitions_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TransitionsTest_TransitionArray_FullFieldTransitions_Test_test_info_() {
    *TransitionsTest_TransitionArray_FullFieldTransitions_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8bc6_58bc6);
        string::ctor_0(t_1.p(), c"TransitionsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TransitionArray_FullFieldTransitions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    94,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                94,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                94,
            ),
            __Cr_unique_ptr_8bc6_58bc6::release({
                *t_4.p() = make_unique_abed();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TransitionsTest_TransitionArray_FullFieldTransitions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsTest_TransitionArray_DifferentFieldNames_Test {
    pub base: TestWithNativeContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsTest_TransitionArray_DifferentFieldNames_Test_vtable {
    pub destroy: unsafe fn(*mut TransitionsTest_TransitionArray_DifferentFieldNames_Test),
    pub delete: unsafe fn(*mut TransitionsTest_TransitionArray_DifferentFieldNames_Test),
    pub SetUp: unsafe fn(*mut TransitionsTest_TransitionArray_DifferentFieldNames_Test),
    pub TearDown: unsafe fn(*mut TransitionsTest_TransitionArray_DifferentFieldNames_Test),
    pub TestBody: unsafe fn(*mut TransitionsTest_TransitionArray_DifferentFieldNames_Test),
    pub Setup: unsafe fn(
        *mut TransitionsTest_TransitionArray_DifferentFieldNames_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TransitionsTest_TransitionArray_DifferentFieldNames_Test_VTABLE: rt::Const<(
    rt::VTable<TransitionsTest_TransitionArray_DifferentFieldNames_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TransitionsTest_TransitionArray_DifferentFieldNames_Test_vtable {
        destroy: TransitionsTest_TransitionArray_DifferentFieldNames_Test::dtor,
        delete: |p0| unsafe {
            TransitionsTest_TransitionArray_DifferentFieldNames_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TransitionsTest_TransitionArray_DifferentFieldNames_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TransitionsTest_TransitionArray_DifferentFieldNames_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let PROPS_COUNT: i32 = 10;
        let mut names: [Handle_String_; 10] = {
            rt::large!(v_1, [Handle_String_; 10]);
            rt::construct_array(v_1 as *mut Handle_String_, 10usize, |e_2| *e_2 = Handle_String_::new());
            *v_1
        };
        let mut maps: [Handle_Map; 10] = {
            rt::large!(v_3, [Handle_Map; 10]);
            rt::construct_array(v_3 as *mut Handle_Map, 10usize, |e_4| *e_4 = Handle_Map::new());
            *v_3
        };
        let attributes: PropertyAttributes = NONE;
        let map0 = DirectHandle_Map::new_Map(Map::Create(isolate, 0));
        rt::check!(
            IsSmi_0_usize(Map::raw_transitions(map0.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsSmi(map0->raw_transitions())"
        );
        for i in 0..PROPS_COUNT {
            rt::large!(buffer, array_i8_64);
            SNPrintF(span_i8::new_i8_64(buffer), c"prop%d".as_ptr(), rt::va!(i));
            let name =
                Factory::InternalizeUtf8String(factory, string_view::__Cr_new_i8_ptr_1bb49(array_i8_64::data(buffer)));
            let map: Handle_Map = Map::CopyWithField(
                isolate,
                map0,
                DirectHandle_Name::new_String_(name),
                FieldType::Any_Isolate_ptr(isolate),
                attributes,
                property_constness::kMutable,
                Representation::Tagged(),
                OMIT_TRANSITION,
            )
            .ToHandleChecked();
            *(&raw mut names as *mut Handle_String_).offset(i as isize) = name;
            *(&raw mut maps as *mut Handle_Map).offset(i as isize) = map;
            TransitionsAccessor::Insert(
                isolate,
                map0,
                DirectHandle_Name::new_String_(name),
                DirectHandle_Map::new_Map(map),
                PROPERTY_TRANSITION,
            );
        }
        let mut transitions = TransitionsAccessor::new(isolate, map0.op_deref(), false);
        for i in 0..PROPS_COUNT {
            let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(
                (*(&raw mut maps as *mut Handle_Map).offset(i as isize)).op_deref(),
                TransitionsAccessor::SearchTransition(
                    &raw mut transitions,
                    Tagged_Name::new_String_((*(&raw mut names as *mut Handle_String_).offset(i as isize)).op_deref()),
                    property_kind::kData,
                    attributes,
                ),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"*maps[i] == transitions.SearchTransition( *names[i], PropertyKind::kData, attributes)"
            );
        }
        for i in 0..PROPS_COUNT {
            let key = TransitionsAccessor::GetKey(&raw mut transitions, i);
            let target = TransitionsAccessor::GetTarget(&raw mut transitions, i);
            for _ in 0..PROPS_COUNT {
                if (*(&raw mut names as *mut Handle_String_).offset(i as isize))
                    .op_deref()
                    .base
                    .base
                    .op_eq_1_usize(key.base.base)
                {
                    let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(
                        (*(&raw mut maps as *mut Handle_Map).offset(i as isize)).op_deref(),
                        target,
                    );
                    rt::check!(_cmp, V8_Fatal, c"*maps[i] == target");
                    break;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const TransitionsTest_TransitionArray_DifferentFieldNames_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TransitionsTest_TransitionArray_DifferentFieldNames_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TransitionsTest_TransitionArray_DifferentFieldNames_Test_test_info_() {
    *TransitionsTest_TransitionArray_DifferentFieldNames_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_826d);
        string::ctor_0(t_1.p(), c"TransitionsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TransitionArray_DifferentFieldNames".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    154,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                154,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                154,
            ),
            unique_ptr_826d::release({
                *t_4.p() = __Cr_make_unique_0b71_712_00b71();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TransitionsTest_TransitionArray_DifferentFieldNames_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributesSimple_Test {
    pub base: TestWithNativeContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributesSimple_Test_vtable {
    pub destroy: unsafe fn(*mut TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributesSimple_Test),
    pub delete: unsafe fn(*mut TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributesSimple_Test),
    pub SetUp: unsafe fn(*mut TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributesSimple_Test),
    pub TearDown: unsafe fn(*mut TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributesSimple_Test),
    pub TestBody: unsafe fn(*mut TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributesSimple_Test),
    pub Setup: unsafe fn(
        *mut TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributesSimple_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributesSimple_Test_VTABLE: rt::Const<(
    rt::VTable<TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributesSimple_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributesSimple_Test_vtable {
        destroy: TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributesSimple_Test::dtor,
        delete: |p0| unsafe {
            TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributesSimple_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributesSimple_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributesSimple_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let map0 = DirectHandle_Map::new_Map(Map::Create(isolate, 0));
        rt::check!(
            IsSmi_0_usize(Map::raw_transitions(map0.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsSmi(map0->raw_transitions())"
        );
        let ATTRS_COUNT: i32 = (READ_ONLY as i32 | DONT_ENUM as i32 | DONT_DELETE as i32) + 1;
        let mut attr_maps: [Handle_Map; 8] = {
            rt::large!(v_1, [Handle_Map; 8]);
            rt::construct_array(v_1 as *mut Handle_Map, 8usize, |e_2| *e_2 = Handle_Map::new());
            *v_1
        };
        let name = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"foo".as_ptr(), __size_: 3 },
        ));
        // Add transitions for same field name but different attributes.
        for i in 0..ATTRS_COUNT {
            let attributes = PropertyAttributesFromInt(i);
            let map: Handle_Map = Map::CopyWithField(
                isolate,
                map0,
                DirectHandle_Name::new_String__DirectHandle_String_(name),
                FieldType::Any_Isolate_ptr(isolate),
                attributes,
                property_constness::kMutable,
                Representation::Tagged(),
                OMIT_TRANSITION,
            )
            .ToHandleChecked();
            *(&raw mut attr_maps as *mut Handle_Map).offset(i as isize) = map;
            TransitionsAccessor::Insert(
                isolate,
                map0,
                DirectHandle_Name::new_String__DirectHandle_String_(name),
                DirectHandle_Map::new_Map(map),
                PROPERTY_TRANSITION,
            );
        }
        // Ensure that transitions for |name| field are valid.
        let mut transitions = TransitionsAccessor::new(isolate, map0.op_deref(), false);
        for i in 0..ATTRS_COUNT {
            let attributes = PropertyAttributesFromInt(i);
            let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(
                (*(&raw mut attr_maps as *mut Handle_Map).offset(i as isize)).op_deref(),
                TransitionsAccessor::SearchTransition(
                    &raw mut transitions,
                    Tagged_Name::new_String_(name.op_deref()),
                    property_kind::kData,
                    attributes,
                ),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"*attr_maps[i] == transitions.SearchTransition( *name, PropertyKind::kData, attributes)"
            );
            let _cmp = CmpEQImpl_d668(name.op_deref(), TransitionsAccessor::GetKey(&raw mut transitions, i));
            rt::check!(_cmp, V8_Fatal, c"*name == transitions.GetKey(i)");
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributesSimple_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributesSimple_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributesSimple_Test_test_info_() {
    *TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributesSimple_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5f7d);
        string::ctor_0(t_1.p(), c"TransitionsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TransitionArray_SameFieldNamesDifferentAttributesSimple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    201,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                201,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                201,
            ),
            unique_ptr_5f7d::release({
                *t_4.p() = make_unique_4a1f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributesSimple_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributes_Test {
    pub base: TestWithNativeContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributes_Test_vtable {
    pub destroy: unsafe fn(*mut TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributes_Test),
    pub delete: unsafe fn(*mut TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributes_Test),
    pub SetUp: unsafe fn(*mut TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributes_Test),
    pub TearDown: unsafe fn(*mut TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributes_Test),
    pub TestBody: unsafe fn(*mut TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributes_Test),
    pub Setup: unsafe fn(
        *mut TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributes_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributes_Test_VTABLE: rt::Const<(
    rt::VTable<TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributes_Test_vtable {
        destroy: TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributes_Test::dtor,
        delete: |p0| unsafe {
            TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributes_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let PROPS_COUNT: i32 = 10;
        let mut names: [Handle_String_; 10] = {
            rt::large!(v_1, [Handle_String_; 10]);
            rt::construct_array(v_1 as *mut Handle_String_, 10usize, |e_2| *e_2 = Handle_String_::new());
            *v_1
        };
        let mut maps: [Handle_Map; 10] = {
            rt::large!(v_3, [Handle_Map; 10]);
            rt::construct_array(v_3 as *mut Handle_Map, 10usize, |e_4| *e_4 = Handle_Map::new());
            *v_3
        };
        let map0 = DirectHandle_Map::new_Map(Map::Create(isolate, 0));
        rt::check!(
            IsSmi_0_usize(Map::raw_transitions(map0.op_arrow().op_arrow().op_arrow()).base),
            V8_Fatal,
            c"IsSmi(map0->raw_transitions())"
        );
        // Some number of fields.
        for i in 0..PROPS_COUNT {
            rt::large!(buffer, array_i8_64);
            SNPrintF(span_i8::new_i8_64(buffer), c"prop%d".as_ptr(), rt::va!(i));
            let name =
                Factory::InternalizeUtf8String(factory, string_view::__Cr_new_i8_ptr_1bb49(array_i8_64::data(buffer)));
            let map: Handle_Map = Map::CopyWithField(
                isolate,
                map0,
                DirectHandle_Name::new_String_(name),
                FieldType::Any_Isolate_ptr(isolate),
                NONE,
                property_constness::kMutable,
                Representation::Tagged(),
                OMIT_TRANSITION,
            )
            .ToHandleChecked();
            *(&raw mut names as *mut Handle_String_).offset(i as isize) = name;
            *(&raw mut maps as *mut Handle_Map).offset(i as isize) = map;
            TransitionsAccessor::Insert(
                isolate,
                map0,
                DirectHandle_Name::new_String_(name),
                DirectHandle_Map::new_Map(map),
                PROPERTY_TRANSITION,
            );
        }
        let ATTRS_COUNT: i32 = (READ_ONLY as i32 | DONT_ENUM as i32 | DONT_DELETE as i32) + 1;
        let mut attr_maps: [Handle_Map; 8] = {
            rt::large!(v_5, [Handle_Map; 8]);
            rt::construct_array(v_5 as *mut Handle_Map, 8usize, |e_6| *e_6 = Handle_Map::new());
            *v_5
        };
        let name = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"foo".as_ptr(), __size_: 3 },
        ));
        // Add transitions for same field name but different attributes.
        for i in 0..ATTRS_COUNT {
            let attributes = PropertyAttributesFromInt(i);
            let map: Handle_Map = Map::CopyWithField(
                isolate,
                map0,
                DirectHandle_Name::new_String__DirectHandle_String_(name),
                FieldType::Any_Isolate_ptr(isolate),
                attributes,
                property_constness::kMutable,
                Representation::Tagged(),
                OMIT_TRANSITION,
            )
            .ToHandleChecked();
            *(&raw mut attr_maps as *mut Handle_Map).offset(i as isize) = map;
            TransitionsAccessor::Insert(
                isolate,
                map0,
                DirectHandle_Name::new_String__DirectHandle_String_(name),
                DirectHandle_Map::new_Map(map),
                PROPERTY_TRANSITION,
            );
        }
        // Ensure that transitions for |name| field are valid.
        let mut transitions = TransitionsAccessor::new(isolate, map0.op_deref(), false);
        for i in 0..ATTRS_COUNT {
            let attr = PropertyAttributesFromInt(i);
            let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(
                (*(&raw mut attr_maps as *mut Handle_Map).offset(i as isize)).op_deref(),
                TransitionsAccessor::SearchTransition(
                    &raw mut transitions,
                    Tagged_Name::new_String_(name.op_deref()),
                    property_kind::kData,
                    attr,
                ),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"*attr_maps[i] == transitions.SearchTransition(*name, PropertyKind::kData, attr)"
            );
        }
        let _cmp = CmpEQImpl_i32_i32(
            PROPS_COUNT.wrapping_add(ATTRS_COUNT),
            TransitionsAccessor::NumberOfTransitions(&raw mut transitions),
        );
        rt::check!(_cmp, V8_Fatal, c"PROPS_COUNT + ATTRS_COUNT == transitions.NumberOfTransitions()");
        for i in 0..PROPS_COUNT.wrapping_add(ATTRS_COUNT) {
            let key = TransitionsAccessor::GetKey(&raw mut transitions, i);
            let target = TransitionsAccessor::GetTarget(&raw mut transitions, i);
            if key.base.base.op_eq_1_usize(name.op_deref().base.base) {
                // Attributes transition.
                let attributes: PropertyAttributes = Map::GetLastDescriptorDetails(target.op_arrow()).attributes();
                let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(
                    (*(&raw mut attr_maps as *mut Handle_Map).offset(attributes as i32 as isize)).op_deref(),
                    target,
                );
                rt::check!(_cmp, V8_Fatal, c"*attr_maps[static_cast<int>(attributes)] == target");
            } else {
                for j in 0..PROPS_COUNT {
                    if (*(&raw mut names as *mut Handle_String_).offset(j as isize))
                        .op_deref()
                        .base
                        .base
                        .op_eq_1_usize(key.base.base)
                    {
                        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(
                            (*(&raw mut maps as *mut Handle_Map).offset(j as isize)).op_deref(),
                            target,
                        );
                        rt::check!(_cmp, V8_Fatal, c"*maps[j] == target");
                        break;
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributes_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributes_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributes_Test_test_info_() {
    *TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributes_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_23d7);
        string::ctor_0(t_1.p(), c"TransitionsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TransitionArray_SameFieldNamesDifferentAttributes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    241,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                241,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                241,
            ),
            unique_ptr_23d7::release({
                *t_4.p() = make_unique_0b92();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TransitionsTest_TransitionArray_SameFieldNamesDifferentAttributes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsUninitializedTest_TransitionArray_InsertToBinarySearchSizeAfterRehashing_Test {
    pub base: TestWithPlatform,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsUninitializedTest_TransitionArray_InsertToBinarySearchSizeAfterRehashing_Test_vtable {
    pub destroy:
        unsafe fn(*mut TransitionsUninitializedTest_TransitionArray_InsertToBinarySearchSizeAfterRehashing_Test),
    pub delete:
        unsafe fn(*mut TransitionsUninitializedTest_TransitionArray_InsertToBinarySearchSizeAfterRehashing_Test),
    pub SetUp: unsafe fn(*mut TransitionsUninitializedTest_TransitionArray_InsertToBinarySearchSizeAfterRehashing_Test),
    pub TearDown:
        unsafe fn(*mut TransitionsUninitializedTest_TransitionArray_InsertToBinarySearchSizeAfterRehashing_Test),
    pub TestBody:
        unsafe fn(*mut TransitionsUninitializedTest_TransitionArray_InsertToBinarySearchSizeAfterRehashing_Test),
    pub Setup: unsafe fn(
        *mut TransitionsUninitializedTest_TransitionArray_InsertToBinarySearchSizeAfterRehashing_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TransitionsUninitializedTest_TransitionArray_InsertToBinarySearchSizeAfterRehashing_Test_VTABLE: rt::Const<
    (rt::VTable<TransitionsUninitializedTest_TransitionArray_InsertToBinarySearchSizeAfterRehashing_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TransitionsUninitializedTest_TransitionArray_InsertToBinarySearchSizeAfterRehashing_Test_vtable {
        destroy: TransitionsUninitializedTest_TransitionArray_InsertToBinarySearchSizeAfterRehashing_Test::dtor,
        delete: |p0| unsafe {
            TransitionsUninitializedTest_TransitionArray_InsertToBinarySearchSizeAfterRehashing_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TransitionsUninitializedTest_TransitionArray_InsertToBinarySearchSizeAfterRehashing_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TransitionsUninitializedTest_TransitionArray_InsertToBinarySearchSizeAfterRehashing_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut rehash_snapshot = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut rehash_snapshot, &raw mut (*v8_flags.p()).rehash_snapshot, true);
        let _rehash_snapshot = rt::guard(&raw mut rehash_snapshot);
        let mut hash_seed = rt::room!(FlagScope_usize);
        FlagScope_usize::ctor(&raw mut hash_seed, &raw mut (*v8_flags.p()).hash_seed, 42);
        let _hash_seed = rt::guard(&raw mut hash_seed);
        let mut allow_natives_syntax = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut allow_natives_syntax, &raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _allow_natives_syntax = rt::guard(&raw mut allow_natives_syntax);
        DisableEmbeddedBlobRefcounting();
        let mut blob = rt::room!(StartupData);
        let initial_size: i32 = TransitionArray::kMaxElementsForLinearSearch - 3;
        let final_size: i32 = TransitionArray::kMaxElementsForLinearSearch + 3;
        let mut allocator = unique_ptr_Allocator::new_default_delete_Allocator_0_Allocator_ptr(
            ArrayBuffer_Allocator::NewDefaultAllocator(),
        );
        let _allocator = rt::guard(&raw mut allocator);
        {
            rt::large!(testing_params, Isolate_CreateParams);
            Isolate_CreateParams::ctor(testing_params);
            let _testing_params = rt::guard(testing_params);
            (*testing_params).array_buffer_allocator = allocator.get();
            let mut creator = rt::room!(SnapshotCreator);
            SnapshotCreator::ctor(&raw mut creator, testing_params);
            let _creator = rt::guard(&raw mut creator);
            let isolate = SnapshotCreator::GetIsolate(&raw mut creator);
            {
                let _handle_scope = rt::scoped(HandleScope::new(isolate));
                let context = Context::New(
                    isolate,
                    std::ptr::null_mut::<ExtensionConfiguration>(),
                    MaybeLocal_ObjectTemplate::new(),
                    MaybeLocal_Value::new(),
                    DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    std::ptr::null_mut::<MicrotaskQueue>(),
                    DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                );
                let mut context_scope = rt::room!(Context_Scope);
                Context_Scope::ctor(&raw mut context_scope, context);
                let _context_scope = rt::guard(&raw mut context_scope);
                // Get the cached map for empty objects
                let i_isolate = isolate as *mut Isolate;
                let obj = Object::New(isolate);
                let first_map = direct_handle_Map(
                    HeapObject::map(
                        Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const obj), false)
                            .op_arrow()
                            .op_arrow()
                            .op_arrow() as *const HeapObject,
                    ),
                    i_isolate,
                );
                // Ensure that the transition array is empty initially.
                let mut transitions = TestTransitionsAccessor::new(i_isolate, first_map);
                let _cmp = CmpEQImpl_i32_i32(0, TransitionsAccessor::NumberOfTransitions(&raw mut transitions.base));
                rt::check!(_cmp, V8_Fatal, c"0 == transitions.NumberOfTransitions()");
                // Insert some transitions to grow the transition array, we'll rehash
                // later using the snapshot which "shuffles" the entries in hash order.
                let null_value = Local_Value::new_Primitive(Null(isolate));
                let mut objects = LocalVector_Value::new(isolate);
                let _objects = rt::guard(&raw mut objects);
                for i in 0..initial_size {
                    let mut prop_name = rt::room!(string);
                    {
                        rt::temp!(t_1, string);
                        op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut prop_name, c"prop_".as_ptr(), {
                            to_string_i32(t_1.p(), i);
                            t_1.live()
                        });
                    }
                    let _prop_name = rt::guard(&raw mut prop_name);
                    let name = MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                        isolate,
                        string::c_str(&raw const prop_name),
                        new_string_type::kNormal,
                        -1,
                    ));
                    let new_obj = Object::New(isolate);
                    Object::Set_Local_Context_Local_Value_Local_Value(
                        Local_Object::op_arrow(&raw const new_obj),
                        context,
                        Local_Value::new_String_(name),
                        null_value,
                    )
                    .Check();
                    LocalVector_Value::push_back(&raw mut objects, Local_Value::new_Object(new_obj));
                }
                Object::Set_Local_Context_Local_Value_Local_Value(
                    Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context))),
                    context,
                    Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                        isolate,
                        c"objects_for_transitions".as_ptr(),
                        new_string_type::kNormal,
                        -1,
                    ))),
                    Local_Value::new_Array(Array::New_Local_Value_ptr(
                        isolate,
                        LocalVector_Value::data(&raw mut objects),
                        LocalVector_Value::size(&raw const objects),
                    )),
                )
                .Check();
                SnapshotCreator::SetDefaultContext(
                    &raw mut creator,
                    context,
                    SerializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    SerializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    SerializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                );
                // Verify that the cached map has initial_size transitions.
                let mut transitions = TestTransitionsAccessor::new(i_isolate, first_map);
                let _cmp = CmpEQImpl_i32_i32(
                    initial_size,
                    TransitionsAccessor::NumberOfTransitions(&raw mut transitions.base),
                );
                rt::check!(_cmp, V8_Fatal, c"initial_size == transitions.NumberOfTransitions()");
            }
            blob = SnapshotCreator::CreateBlob(&raw mut creator, snapshot_creator_function_code_handling::kClear);
            rt::check!(StartupData::CanBeRehashed(&raw const blob), V8_Fatal, c"blob.CanBeRehashed()");
        }
        // Create a new isolate from the snapshot with rehashing enabled.
        let mut hash_seed_rehash = rt::room!(FlagScope_usize);
        FlagScope_usize::ctor(&raw mut hash_seed_rehash, &raw mut (*v8_flags.p()).hash_seed, 1337);
        let _hash_seed_rehash = rt::guard(&raw mut hash_seed_rehash);
        rt::large!(testing_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(testing_params);
        let _testing_params_2 = rt::guard(testing_params);
        (*testing_params).array_buffer_allocator = allocator.get();
        (*testing_params).snapshot_blob = &raw const blob;
        let isolate = crate::include::v8_isolate::Isolate::New(testing_params);
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
            let _cmp = CmpEQImpl_usize_usize(1337, HashSeed::new_Isolate_ptr(isolate as *mut Isolate).seed());
            rt::check!(
                _cmp,
                V8_Fatal,
                c"static_cast<uint64_t>(1337) == HashSeed(reinterpret_cast<Isolate*>(isolate)).seed()"
            );
            let _handle_scope_2 = rt::scoped(HandleScope::new(isolate));
            let context = Context::New(
                isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal_ObjectTemplate::new(),
                MaybeLocal_Value::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::check!(!context.base.base.IsEmpty(), V8_Fatal, c"!context.IsEmpty()");
            let mut context_scope = rt::room!(Context_Scope);
            Context_Scope::ctor(&raw mut context_scope, context);
            let _context_scope_2 = rt::guard(&raw mut context_scope);
            // Get the cached map for empty objects.
            let i_isolate = isolate as *mut Isolate;
            let obj = Object::New(isolate);
            let first_map = direct_handle_Map(
                HeapObject::map(
                    Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const obj), false)
                        .op_arrow()
                        .op_arrow()
                        .op_arrow() as *const HeapObject,
                ),
                i_isolate,
            );
            // Verify that the cached map still has initial_size transitions.
            let mut transitions = TestTransitionsAccessor::new(i_isolate, first_map);
            let _cmp =
                CmpEQImpl_i32_i32(initial_size, TransitionsAccessor::NumberOfTransitions(&raw mut transitions.base));
            rt::check!(_cmp, V8_Fatal, c"initial_size == transitions.NumberOfTransitions()");
            let null_value = Local_Value::new_Primitive(Null(isolate));
            {
                let mut objects = LocalVector_Value::new(isolate);
                let _objects_2 = rt::guard(&raw mut objects);
                // Insert some transitions to grow the rehashed transition array beyond
                // linear search size
                for i in initial_size..final_size {
                    let mut prop_name = rt::room!(string);
                    {
                        rt::temp!(t_2, string);
                        op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut prop_name, c"prop_".as_ptr(), {
                            to_string_i32(t_2.p(), i);
                            t_2.live()
                        });
                    }
                    let _prop_name_2 = rt::guard(&raw mut prop_name);
                    let name = MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                        isolate,
                        string::c_str(&raw const prop_name),
                        new_string_type::kNormal,
                        -1,
                    ));
                    let new_obj = Object::New(isolate);
                    Object::Set_Local_Context_Local_Value_Local_Value(
                        Local_Object::op_arrow(&raw const new_obj),
                        context,
                        Local_Value::new_String_(name),
                        null_value,
                    )
                    .Check();
                    LocalVector_Value::push_back(&raw mut objects, Local_Value::new_Object(new_obj));
                }
                Object::Set_Local_Context_Local_Value_Local_Value(
                    Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context))),
                    context,
                    Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                        isolate,
                        c"objects_for_transitions_2".as_ptr(),
                        new_string_type::kNormal,
                        -1,
                    ))),
                    Local_Value::new_Array(Array::New_Local_Value_ptr(
                        isolate,
                        LocalVector_Value::data(&raw mut objects),
                        LocalVector_Value::size(&raw const objects),
                    )),
                )
                .Check();
                let mut transitions = TestTransitionsAccessor::new(i_isolate, first_map);
                let _cmp =
                    CmpEQImpl_i32_i32(final_size, TransitionsAccessor::NumberOfTransitions(&raw mut transitions.base));
                rt::check!(_cmp, V8_Fatal, c"final_size == transitions.NumberOfTransitions()");
            }
            // Check existing transitions could be found after rehashing.
            {
                let mut objects = LocalVector_Value::new(isolate);
                let _objects_3 = rt::guard(&raw mut objects);
                for i in 0..final_size {
                    let mut prop_name = rt::room!(string);
                    {
                        rt::temp!(t_3, string);
                        op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut prop_name, c"prop_".as_ptr(), {
                            to_string_i32(t_3.p(), i);
                            t_3.live()
                        });
                    }
                    let _prop_name_3 = rt::guard(&raw mut prop_name);
                    let name = MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                        isolate,
                        string::c_str(&raw const prop_name),
                        new_string_type::kNormal,
                        -1,
                    ));
                    let new_obj = Object::New(isolate);
                    Object::Set_Local_Context_Local_Value_Local_Value(
                        Local_Object::op_arrow(&raw const new_obj),
                        context,
                        Local_Value::new_String_(name),
                        null_value,
                    )
                    .Check();
                    LocalVector_Value::push_back(&raw mut objects, Local_Value::new_Object(new_obj));
                }
                Object::Set_Local_Context_Local_Value_Local_Value(
                    Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context))),
                    context,
                    Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                        isolate,
                        c"objects_for_transitions_3".as_ptr(),
                        new_string_type::kNormal,
                        -1,
                    ))),
                    Local_Value::new_Array(Array::New_Local_Value_ptr(
                        isolate,
                        LocalVector_Value::data(&raw mut objects),
                        LocalVector_Value::size(&raw const objects),
                    )),
                )
                .Check();
                let mut transitions = TestTransitionsAccessor::new(i_isolate, first_map);
                let _cmp =
                    CmpEQImpl_i32_i32(final_size, TransitionsAccessor::NumberOfTransitions(&raw mut transitions.base));
                rt::check!(_cmp, V8_Fatal, c"final_size == transitions.NumberOfTransitions()");
            }
        }
        crate::include::v8_isolate::Isolate::Dispose(isolate);
        if !(blob.data as *mut i8).is_null() {
            rt::operator_delete(blob.data as *mut rt::c_void);
        }
        FreeCurrentEmbeddedBlob();
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithPlatform::ctor(this as *mut TestWithPlatform);
        (*this).base.base.vptr =
            &raw const TransitionsUninitializedTest_TransitionArray_InsertToBinarySearchSizeAfterRehashing_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }
}

pub static TransitionsUninitializedTest_TransitionArray_InsertToBinarySearchSizeAfterRehashing_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TransitionsUninitializedTest_TransitionArray_InsertToBinarySearchSizeAfterRehashing_Test_test_info_()
 {
    *TransitionsUninitializedTest_TransitionArray_InsertToBinarySearchSizeAfterRehashing_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_7471_57471);
        string::ctor_0(t_1.p(), c"TransitionsUninitializedTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TransitionArray_InsertToBinarySearchSizeAfterRehashing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    319,
                );
                t_2.live()
            },
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver_TestWithPlatform::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver_TestWithPlatform::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                319,
            ),
            __Cr_unique_ptr_7471_57471::release({
                *t_4.p() = make_unique_48e3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TransitionsUninitializedTest_TransitionArray_InsertToBinarySearchSizeAfterRehashing_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithPlatform::dtor(this as *mut TestWithPlatform); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsUninitializedTest_TransitionArray_RehashNoDuplicatesWithinLinearSearchSize_Test {
    pub base: TestWithPlatform,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsUninitializedTest_TransitionArray_RehashNoDuplicatesWithinLinearSearchSize_Test_vtable {
    pub destroy:
        unsafe fn(*mut TransitionsUninitializedTest_TransitionArray_RehashNoDuplicatesWithinLinearSearchSize_Test),
    pub delete:
        unsafe fn(*mut TransitionsUninitializedTest_TransitionArray_RehashNoDuplicatesWithinLinearSearchSize_Test),
    pub SetUp:
        unsafe fn(*mut TransitionsUninitializedTest_TransitionArray_RehashNoDuplicatesWithinLinearSearchSize_Test),
    pub TearDown:
        unsafe fn(*mut TransitionsUninitializedTest_TransitionArray_RehashNoDuplicatesWithinLinearSearchSize_Test),
    pub TestBody:
        unsafe fn(*mut TransitionsUninitializedTest_TransitionArray_RehashNoDuplicatesWithinLinearSearchSize_Test),
    pub Setup: unsafe fn(
        *mut TransitionsUninitializedTest_TransitionArray_RehashNoDuplicatesWithinLinearSearchSize_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TransitionsUninitializedTest_TransitionArray_RehashNoDuplicatesWithinLinearSearchSize_Test_VTABLE:
    rt::Const<(
        rt::VTable<TransitionsUninitializedTest_TransitionArray_RehashNoDuplicatesWithinLinearSearchSize_Test_vtable>,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TransitionsUninitializedTest_TransitionArray_RehashNoDuplicatesWithinLinearSearchSize_Test_vtable {
        destroy: TransitionsUninitializedTest_TransitionArray_RehashNoDuplicatesWithinLinearSearchSize_Test::dtor,
        delete: |p0| unsafe {
            TransitionsUninitializedTest_TransitionArray_RehashNoDuplicatesWithinLinearSearchSize_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TransitionsUninitializedTest_TransitionArray_RehashNoDuplicatesWithinLinearSearchSize_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TransitionsUninitializedTest_TransitionArray_RehashNoDuplicatesWithinLinearSearchSize_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut rehash_snapshot = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut rehash_snapshot, &raw mut (*v8_flags.p()).rehash_snapshot, true);
        let _rehash_snapshot = rt::guard(&raw mut rehash_snapshot);
        let mut hash_seed = rt::room!(FlagScope_usize);
        FlagScope_usize::ctor(&raw mut hash_seed, &raw mut (*v8_flags.p()).hash_seed, 42);
        let _hash_seed = rt::guard(&raw mut hash_seed);
        let mut allow_natives_syntax = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut allow_natives_syntax, &raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _allow_natives_syntax = rt::guard(&raw mut allow_natives_syntax);
        DisableEmbeddedBlobRefcounting();
        let mut blob = rt::room!(StartupData);
        // Stay within linear search size.
        let initial_size: i32 = TransitionArray::kMaxElementsForLinearSearch / 2;
        let mut allocator = unique_ptr_Allocator::new_default_delete_Allocator_0_Allocator_ptr(
            ArrayBuffer_Allocator::NewDefaultAllocator(),
        );
        let _allocator = rt::guard(&raw mut allocator);
        {
            rt::large!(testing_params, Isolate_CreateParams);
            Isolate_CreateParams::ctor(testing_params);
            let _testing_params = rt::guard(testing_params);
            (*testing_params).array_buffer_allocator = allocator.get();
            let mut creator = rt::room!(SnapshotCreator);
            SnapshotCreator::ctor(&raw mut creator, testing_params);
            let _creator = rt::guard(&raw mut creator);
            let isolate = SnapshotCreator::GetIsolate(&raw mut creator);
            {
                let _handle_scope = rt::scoped(HandleScope::new(isolate));
                let context = Context::New(
                    isolate,
                    std::ptr::null_mut::<ExtensionConfiguration>(),
                    MaybeLocal_ObjectTemplate::new(),
                    MaybeLocal_Value::new(),
                    DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    std::ptr::null_mut::<MicrotaskQueue>(),
                    DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                );
                let mut context_scope = rt::room!(Context_Scope);
                Context_Scope::ctor(&raw mut context_scope, context);
                let _context_scope = rt::guard(&raw mut context_scope);
                let i_isolate = isolate as *mut Isolate;
                let obj = Object::New(isolate);
                let first_map = direct_handle_Map(
                    HeapObject::map(
                        Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const obj), false)
                            .op_arrow()
                            .op_arrow()
                            .op_arrow() as *const HeapObject,
                    ),
                    i_isolate,
                );
                let mut transitions = TestTransitionsAccessor::new(i_isolate, first_map);
                let _cmp = CmpEQImpl_i32_i32(0, TransitionsAccessor::NumberOfTransitions(&raw mut transitions.base));
                rt::check!(_cmp, V8_Fatal, c"0 == transitions.NumberOfTransitions()");
                // Insert transitions that will be rehashed on deserialization.
                let null_value = Local_Value::new_Primitive(Null(isolate));
                let mut objects = LocalVector_Value::new(isolate);
                let _objects = rt::guard(&raw mut objects);
                for i in 0..initial_size {
                    let mut prop_name = rt::room!(string);
                    {
                        rt::temp!(t_1, string);
                        op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut prop_name, c"prop_".as_ptr(), {
                            to_string_i32(t_1.p(), i);
                            t_1.live()
                        });
                    }
                    let _prop_name = rt::guard(&raw mut prop_name);
                    let name = MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                        isolate,
                        string::c_str(&raw const prop_name),
                        new_string_type::kNormal,
                        -1,
                    ));
                    let new_obj = Object::New(isolate);
                    Object::Set_Local_Context_Local_Value_Local_Value(
                        Local_Object::op_arrow(&raw const new_obj),
                        context,
                        Local_Value::new_String_(name),
                        null_value,
                    )
                    .Check();
                    LocalVector_Value::push_back(&raw mut objects, Local_Value::new_Object(new_obj));
                }
                Object::Set_Local_Context_Local_Value_Local_Value(
                    Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context))),
                    context,
                    Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                        isolate,
                        c"objects_for_transitions".as_ptr(),
                        new_string_type::kNormal,
                        -1,
                    ))),
                    Local_Value::new_Array(Array::New_Local_Value_ptr(
                        isolate,
                        LocalVector_Value::data(&raw mut objects),
                        LocalVector_Value::size(&raw const objects),
                    )),
                )
                .Check();
                SnapshotCreator::SetDefaultContext(
                    &raw mut creator,
                    context,
                    SerializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    SerializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    SerializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                );
                let mut transitions = TestTransitionsAccessor::new(i_isolate, first_map);
                let _cmp = CmpEQImpl_i32_i32(
                    initial_size,
                    TransitionsAccessor::NumberOfTransitions(&raw mut transitions.base),
                );
                rt::check!(_cmp, V8_Fatal, c"initial_size == transitions.NumberOfTransitions()");
            }
            blob = SnapshotCreator::CreateBlob(&raw mut creator, snapshot_creator_function_code_handling::kClear);
            rt::check!(StartupData::CanBeRehashed(&raw const blob), V8_Fatal, c"blob.CanBeRehashed()");
        }
        // Deserialize with a different hash seed to trigger rehashing.
        let mut hash_seed_rehash = rt::room!(FlagScope_usize);
        FlagScope_usize::ctor(&raw mut hash_seed_rehash, &raw mut (*v8_flags.p()).hash_seed, 1337);
        let _hash_seed_rehash = rt::guard(&raw mut hash_seed_rehash);
        rt::large!(testing_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(testing_params);
        let _testing_params_2 = rt::guard(testing_params);
        (*testing_params).array_buffer_allocator = allocator.get();
        (*testing_params).snapshot_blob = &raw const blob;
        let isolate = crate::include::v8_isolate::Isolate::New(testing_params);
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
            let _cmp = CmpEQImpl_usize_usize(1337, HashSeed::new_Isolate_ptr(isolate as *mut Isolate).seed());
            rt::check!(
                _cmp,
                V8_Fatal,
                c"static_cast<uint64_t>(1337) == HashSeed(reinterpret_cast<Isolate*>(isolate)).seed()"
            );
            let _handle_scope_2 = rt::scoped(HandleScope::new(isolate));
            let context = Context::New(
                isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal_ObjectTemplate::new(),
                MaybeLocal_Value::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::check!(!context.base.base.IsEmpty(), V8_Fatal, c"!context.IsEmpty()");
            let mut context_scope = rt::room!(Context_Scope);
            Context_Scope::ctor(&raw mut context_scope, context);
            let _context_scope_2 = rt::guard(&raw mut context_scope);
            let i_isolate = isolate as *mut Isolate;
            let obj = Object::New(isolate);
            let first_map = direct_handle_Map(
                HeapObject::map(
                    Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const obj), false)
                        .op_arrow()
                        .op_arrow()
                        .op_arrow() as *const HeapObject,
                ),
                i_isolate,
            );
            // Collect existing transition keys from the rehashed array.
            let mut keys: [Handle_String_; 16] = {
                rt::large!(v_2, [Handle_String_; 16]);
                rt::construct_array(v_2 as *mut Handle_String_, 16usize, |e_3| *e_3 = Handle_String_::new());
                *v_2
            };
            let mut transitions = TestTransitionsAccessor::new(i_isolate, first_map);
            let _cmp =
                CmpEQImpl_i32_i32(initial_size, TransitionsAccessor::NumberOfTransitions(&raw mut transitions.base));
            rt::check!(_cmp, V8_Fatal, c"initial_size == transitions.NumberOfTransitions()");
            for i in 0..initial_size {
                *(&raw mut keys as *mut Handle_String_).offset(i as isize) = handle_String_(
                    Cast_String__Name_Tagged(
                        TransitionsAccessor::GetKey(&raw mut transitions.base, i),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    i_isolate,
                );
            }
            // For each existing transition, create a fresh map and re-insert it with
            // the same field name.
            for i in 0..initial_size {
                let new_map: Handle_Map = Map::CopyWithField(
                    i_isolate,
                    first_map,
                    DirectHandle_Name::new_String_(*(&raw mut keys as *mut Handle_String_).offset(i as isize)),
                    FieldType::Any_Isolate_ptr(i_isolate),
                    NONE,
                    property_constness::kMutable,
                    Representation::Tagged(),
                    OMIT_TRANSITION,
                )
                .ToHandleChecked();
                TransitionsAccessor::Insert(
                    i_isolate,
                    first_map,
                    DirectHandle_Name::new_String_(*(&raw mut keys as *mut Handle_String_).offset(i as isize)),
                    DirectHandle_Map::new_Map(new_map),
                    PROPERTY_TRANSITION,
                );
            }
            // Verify no duplicates were created.
            let mut transitions = TestTransitionsAccessor::new(i_isolate, first_map);
            let _cmp =
                CmpEQImpl_i32_i32(initial_size, TransitionsAccessor::NumberOfTransitions(&raw mut transitions.base));
            rt::check!(_cmp, V8_Fatal, c"initial_size == transitions.NumberOfTransitions()");
        }
        crate::include::v8_isolate::Isolate::Dispose(isolate);
        if !(blob.data as *mut i8).is_null() {
            rt::operator_delete(blob.data as *mut rt::c_void);
        }
        FreeCurrentEmbeddedBlob();
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithPlatform::ctor(this as *mut TestWithPlatform);
        (*this).base.base.vptr =
            &raw const TransitionsUninitializedTest_TransitionArray_RehashNoDuplicatesWithinLinearSearchSize_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }
}

pub static TransitionsUninitializedTest_TransitionArray_RehashNoDuplicatesWithinLinearSearchSize_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TransitionsUninitializedTest_TransitionArray_RehashNoDuplicatesWithinLinearSearchSize_Test_test_info_()
 {
    *TransitionsUninitializedTest_TransitionArray_RehashNoDuplicatesWithinLinearSearchSize_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5b08);
        string::ctor_0(t_1.p(), c"TransitionsUninitializedTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TransitionArray_RehashNoDuplicatesWithinLinearSearchSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    474,
                );
                t_2.live()
            },
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver_TestWithPlatform::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                474,
            ),
            SuiteApiResolver_TestWithPlatform::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                474,
            ),
            unique_ptr_5b08::release({
                *t_4.p() = make_unique_c3af();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TransitionsUninitializedTest_TransitionArray_RehashNoDuplicatesWithinLinearSearchSize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithPlatform::dtor(this as *mut TestWithPlatform); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsTest_TransitionArray_LinearSearchHandlesUnsortedArray_Test {
    pub base: TestWithNativeContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsTest_TransitionArray_LinearSearchHandlesUnsortedArray_Test_vtable {
    pub destroy: unsafe fn(*mut TransitionsTest_TransitionArray_LinearSearchHandlesUnsortedArray_Test),
    pub delete: unsafe fn(*mut TransitionsTest_TransitionArray_LinearSearchHandlesUnsortedArray_Test),
    pub SetUp: unsafe fn(*mut TransitionsTest_TransitionArray_LinearSearchHandlesUnsortedArray_Test),
    pub TearDown: unsafe fn(*mut TransitionsTest_TransitionArray_LinearSearchHandlesUnsortedArray_Test),
    pub TestBody: unsafe fn(*mut TransitionsTest_TransitionArray_LinearSearchHandlesUnsortedArray_Test),
    pub Setup: unsafe fn(
        *mut TransitionsTest_TransitionArray_LinearSearchHandlesUnsortedArray_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TransitionsTest_TransitionArray_LinearSearchHandlesUnsortedArray_Test_VTABLE: rt::Const<(
    rt::VTable<TransitionsTest_TransitionArray_LinearSearchHandlesUnsortedArray_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TransitionsTest_TransitionArray_LinearSearchHandlesUnsortedArray_Test_vtable {
        destroy: TransitionsTest_TransitionArray_LinearSearchHandlesUnsortedArray_Test::dtor,
        delete: |p0| unsafe {
            TransitionsTest_TransitionArray_LinearSearchHandlesUnsortedArray_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TransitionsTest_TransitionArray_LinearSearchHandlesUnsortedArray_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TransitionsTest_TransitionArray_LinearSearchHandlesUnsortedArray_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        // Keep the number of transitions small to ensure linear search is used.
        let kCount: i32 = TransitionArray::kMaxElementsForLinearSearch / 2;
        let map0 = DirectHandle_Map::new_Map(Map::Create(isolate, 0));
        let mut names: [Handle_String_; 16] = {
            rt::large!(v_1, [Handle_String_; 16]);
            rt::construct_array(v_1 as *mut Handle_String_, 16usize, |e_2| *e_2 = Handle_String_::new());
            *v_1
        };
        for i in 0..kCount {
            rt::large!(buffer, array_i8_64);
            SNPrintF(span_i8::new_i8_64(buffer), c"prop%d".as_ptr(), rt::va!(i));
            let name =
                Factory::InternalizeUtf8String(factory, string_view::__Cr_new_i8_ptr_1bb49(array_i8_64::data(buffer)));
            let next: Handle_Map = Map::CopyWithField(
                isolate,
                map0,
                DirectHandle_Name::new_String_(name),
                FieldType::Any_Isolate_ptr(isolate),
                NONE,
                property_constness::kMutable,
                Representation::Tagged(),
                OMIT_TRANSITION,
            )
            .ToHandleChecked();
            TransitionsAccessor::Insert(
                isolate,
                map0,
                DirectHandle_Name::new_String_(name),
                DirectHandle_Map::new_Map(next),
                PROPERTY_TRANSITION,
            );
            *(&raw mut names as *mut Handle_String_).offset(i as isize) = name;
        }
        // Sort by hash, then reverse so the array is no longer in increasing order.
        let mut transitions = TestTransitionsAccessor::new(isolate, map0);
        let _cmp = CmpEQImpl_i32_i32(kCount, TransitionsAccessor::NumberOfTransitions(&raw mut transitions.base));
        rt::check!(_cmp, V8_Fatal, c"kCount == transitions.NumberOfTransitions()");
        let array = TestTransitionsAccessor::transitions(&raw mut transitions);
        TransitionArray::Sort(array.op_arrow(), true);
        let mut i: i32 = 0;
        let mut j: i32 = kCount.wrapping_sub(1);
        while i < j {
            let ki = TransitionArray::GetKey(array.op_arrow(), i);
            let kj = TransitionArray::GetKey(array.op_arrow(), j);
            let ti = TransitionArray::GetRawTarget(array.op_arrow(), i);
            let tj = TransitionArray::GetRawTarget(array.op_arrow(), j);
            TransitionArray::SetKey(array.op_arrow(), i, kj);
            TransitionArray::SetRawTarget(array.op_arrow(), i, tj);
            TransitionArray::SetKey(array.op_arrow(), j, ki);
            TransitionArray::SetRawTarget(array.op_arrow(), j, ti);
            i = i.wrapping_add(1);
            j = j.wrapping_sub(1);
        }
        // Verify that the array is no longer in increasing hash order.
        // Use CHECK_GE to allow for hash collisions.
        let mut i: i32 = 0;
        while i.wrapping_add(1) < kCount {
            let _cmp = CmpGEImpl_u32_u32(
                Name::hash(TransitionArray::GetKey(array.op_arrow(), i).op_arrow()),
                Name::hash(TransitionArray::GetKey(array.op_arrow(), i.wrapping_add(1)).op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"array->GetKey(i)->hash() >= array->GetKey(i + 1)->hash()");
            i = i.wrapping_add(1);
        }
        // Every transition must still be findable.
        let mut transitions = TestTransitionsAccessor::new(isolate, map0);
        let array = TestTransitionsAccessor::transitions(&raw mut transitions);
        for i in 0..kCount {
            let mut insertion: i32 = -1;
            let idx = TransitionArray::SearchNameForTesting(
                array.op_arrow(),
                Tagged_Name::new_String_((*(&raw mut names as *mut Handle_String_).offset(i as isize)).op_deref()),
                &raw mut insertion,
            );
            let _cmp = CmpNEImpl_i32_i32(TransitionArray::kNotFound, idx);
            rt::check!(_cmp, V8_Fatal, c"TransitionArray::kNotFound != idx");
            let _cmp = CmpEQImpl_d668(
                (*(&raw mut names as *mut Handle_String_).offset(i as isize)).op_deref(),
                TransitionArray::GetKey(array.op_arrow(), idx),
            );
            rt::check!(_cmp, V8_Fatal, c"*names[i] == array->GetKey(idx)");
        }
        // Re-inserting any existing key with a fresh target must overwrite in place
        // rather than create a duplicate.
        for i in 0..kCount {
            let fresh = DirectHandle_Map::new_Map(
                Map::CopyWithField(
                    isolate,
                    map0,
                    DirectHandle_Name::new_String_(*(&raw mut names as *mut Handle_String_).offset(i as isize)),
                    FieldType::Any_Isolate_ptr(isolate),
                    NONE,
                    property_constness::kMutable,
                    Representation::Tagged(),
                    OMIT_TRANSITION,
                )
                .ToHandleChecked(),
            );
            TransitionsAccessor::Insert(
                isolate,
                map0,
                DirectHandle_Name::new_String_(*(&raw mut names as *mut Handle_String_).offset(i as isize)),
                fresh,
                PROPERTY_TRANSITION,
            );
            let mut transitions = TestTransitionsAccessor::new(isolate, map0);
            let _cmp = CmpEQImpl_i32_i32(kCount, TransitionsAccessor::NumberOfTransitions(&raw mut transitions.base));
            rt::check!(_cmp, V8_Fatal, c"kCount == transitions.NumberOfTransitions()");
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const TransitionsTest_TransitionArray_LinearSearchHandlesUnsortedArray_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TransitionsTest_TransitionArray_LinearSearchHandlesUnsortedArray_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TransitionsTest_TransitionArray_LinearSearchHandlesUnsortedArray_Test_test_info_() {
    *TransitionsTest_TransitionArray_LinearSearchHandlesUnsortedArray_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_654e);
        string::ctor_0(t_1.p(), c"TransitionsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TransitionArray_LinearSearchHandlesUnsortedArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    591,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                591,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                591,
            ),
            unique_ptr_654e::release({
                *t_4.p() = make_unique_2fe3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TransitionsTest_TransitionArray_LinearSearchHandlesUnsortedArray_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}
