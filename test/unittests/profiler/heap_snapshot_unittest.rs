// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/profiler/heap-snapshot-unittest.cc

use crate::instance_types;
use crate::imports::{
    Json_ctor_Value_ref_e9d08, Json_ctor_e4e80, Json_size_const, ctor_ValueType, newCharReader, op_index, strcmp,
    strncmp,
};
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_isolate::Isolate_Scope;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_message::{ScriptOrigin, ScriptOriginOptions};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_profiler::{HeapProfiler_HeapSnapshotOptions, HeapProfiler_kUnknownObjectId_};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::ObjectTemplate;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_78ad_078ad, __Cr_unique_ptr_ba9f_5ba9f, __Cr_unique_ptr_e1bb_de1bb, __Cr_unique_ptr_f4e9_3f4e9,
    make_unique_T_712, unique_ptr_0d04, unique_ptr_0e81, unique_ptr_115f, unique_ptr_14ff, unique_ptr_2d8f,
    unique_ptr_353a, unique_ptr_398a, unique_ptr_48e3, unique_ptr_58c6, unique_ptr_75a5, unique_ptr_8b6f,
    unique_ptr_8ec5, unique_ptr_CharReader, unique_ptr_a44e, unique_ptr_b7c0, unique_ptr_bdf9, unique_ptr_ce0a,
    unique_ptr_d0e6, unique_ptr_d600, unique_ptr_d7d0, unique_ptr_efa2, unique_ptr_f7da,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tuple::ignore::{__ignore_type, ignore_};
use crate::lib::__vector::vector::vector_JsType;
use crate::lib::deque::{__Cr_deque_04573, __Cr_op_eq_T_T_4611b, __deque_iterator_HeapEntry_f72d};
use crate::lib::json::reader::{CharReaderBuilder, CharReader_vtable};
use crate::lib::json::value::{Value, nullValue};
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, string,
};
use crate::lib::string_view::basic_string_view;
use crate::opaque::SharedFlagTag;
use crate::src::api::api::Utils;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_88ed3};
use crate::src::base::memory::base_WriteUnalignedValue_usize_T_53_e5471;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::common::globals::{
    AllocationHint, BLOCK_SCOPE, CATCH_SCOPE, EVAL_SCOPE, FUNCTION_SCOPE, SCRIPT_SCOPE, ScopeType, allocation_type,
    new_js_object_type,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, FlagValues, v8_flags};
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_object::{HeapObject, IsScript};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_collection::{JSWeakCollection, JSWeakMap};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::script::script_compilation_state;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::tagged_field::TaggedField_Object;
use crate::src::objects::visitors::root;
use crate::src::profiler::heap_profiler::HeapProfiler;
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapGraphEdge, HeapObjectsMap, HeapSnapshot};
use crate::src::wasm::canonical_types::{GetTypeCanonicalizer, TypeCanonicalizer};
use crate::src::wasm::struct_types::{
    StructType, StructTypeBase, StructTypeBase_BuilderImpl_StructType_95ee, kComputeOffsets,
};
use crate::src::wasm::value_type::{
    CanonicalValueType, ModuleTypeIndex, TypeIndex, kNoSuperType, kWasmExternRef, kWasmI32, kWasmI64,
};
use crate::src::wasm::wasm_module::{TypeDefinition, WasmModule};
use crate::src::wasm::wasm_objects::{CreateStructMap, WasmCustomMap, WasmStruct};
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperGT_i32_i32, CmpHelperGT_usize_u32, internal_CmpHelperNE_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_1477_54916,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_HeapSnapshotTest, GetTypeId_TestJSSharedMemoryWithIsolate,
};
use crate::test_::unittests::profiler::heap_snapshot_utils::{
    FindFirstEdgeTo, GetBoolEdge, GetEntryByName, GetEntryFor_Tagged_HeapObject, GetIntEdge, GetNamedEdge, HasNamedEdge,
};
use crate::test_::unittests::test_utils::{
    IsolateWrapper, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin,
    WithIsolateMixin_TestJSSharedMemoryWithPlatform, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
    kNoCounters,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
    internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd,
    internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, SuiteApiResolver_TestJSSharedMemoryWithIsolate, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    CmpHelperSTREQ, CmpHelperSTRNE, GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo,
};
use crate::third_party::libc__::src::src::string::to_string_u32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTest),
    pub delete: unsafe fn(*mut HeapSnapshotTest),
    pub SetUp: unsafe fn(*mut HeapSnapshotTest),
    pub TearDown: unsafe fn(*mut HeapSnapshotTest),
    pub TestBody: unsafe fn(*mut HeapSnapshotTest),
    pub Setup: unsafe fn(*mut HeapSnapshotTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotTest_VTABLE: rt::Const<(rt::VTable<HeapSnapshotTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTest_vtable {
        destroy: HeapSnapshotTest::dtor,
        delete: |p0| unsafe {
            HeapSnapshotTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const HeapSnapshotTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }

    #[inline]
    pub unsafe fn TakeHeapSnapshot(this: *mut Self) -> *mut HeapSnapshot {
        let heap_profiler =
            Heap::heap_profiler(Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let options = HeapProfiler_HeapSnapshotOptions::new();
        HeapProfiler::TakeSnapshot(heap_profiler, options)
    }

    #[inline]
    pub unsafe fn TakeHeapSnapshotJson(ret: *mut Value, this: *mut Self) {
        let heap_profiler =
            Heap::heap_profiler(Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let options = HeapProfiler_HeapSnapshotOptions::new();
        rt::local!(raw_json, string);
        HeapProfiler::TakeSnapshotToString(raw_json, heap_profiler, options);
        let _raw_json = rt::guard(raw_json);
        ctor_ValueType(ret, nullValue);
        let _root = rt::guard(ret);
        rt::local!(builder, CharReaderBuilder);
        Json_ctor_e4e80(builder);
        let _builder = rt::guard(builder);
        let mut reader = unique_ptr_CharReader::new_165(newCharReader(builder));
        let _reader = rt::guard(&raw mut reader);
        let this_1 = reader.op_arrow();
        rt::check!(
            ((**(this_1 as *const *const CharReader_vtable)).parse)(
                this_1,
                string::__Cr_c_str_const_e0295(raw_json),
                string::__Cr_c_str_const_e0295(raw_json).add(string::__Cr_size_const_a6eef(raw_json)),
                ret,
                std::ptr::null_mut::<string>()
            ),
            V8_Fatal,
            c"reader->parse(raw_json.c_str(), raw_json.c_str() + raw_json.size(), &root, nullptr)"
        );
        core::mem::forget(_root);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_Empty_Test {
    pub base: HeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_Empty_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTest_Empty_Test),
    pub delete: unsafe fn(*mut HeapSnapshotTest_Empty_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotTest_Empty_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotTest_Empty_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotTest_Empty_Test),
    pub Setup: unsafe fn(*mut HeapSnapshotTest_Empty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotTest_Empty_Test_VTABLE: rt::Const<(rt::VTable<HeapSnapshotTest_Empty_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapSnapshotTest_Empty_Test_vtable {
            destroy: HeapSnapshotTest_Empty_Test::dtor,
            delete: |p0| unsafe {
                HeapSnapshotTest_Empty_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HeapSnapshotTest_Empty_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HeapSnapshotTest_Empty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotTest::ctor(this as *mut HeapSnapshotTest);
        *(this as *mut *const rt::Table) = &raw const HeapSnapshotTest_Empty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut root = rt::room!(Value);
        HeapSnapshotTest::TakeHeapSnapshotJson(&raw mut root, this as *mut HeapSnapshotTest);
        let _root = rt::guard(&raw mut root);
        rt::local!(meta, Value);
        Json_ctor_Value_ref_e9d08(meta, op_index(op_index(&raw mut root, c"snapshot".as_ptr()), c"meta".as_ptr()));
        let _meta = rt::guard(meta);
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Json_size_const(op_index(meta, c"node_fields".as_ptr())),
            Json_size_const(op_index(meta, c"node_types".as_ptr())),
        );
        rt::check!(_cmp, V8_Fatal, c"meta[\"node_fields\"].size() == meta[\"node_types\"].size()");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Json_size_const(op_index(meta, c"edge_fields".as_ptr())),
            Json_size_const(op_index(meta, c"edge_types".as_ptr())),
        );
        rt::check!(_cmp, V8_Fatal, c"meta[\"edge_fields\"].size() == meta[\"edge_types\"].size()");
    }
}

pub static HeapSnapshotTest_Empty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotTest_Empty_Test_test_info_() {
    *HeapSnapshotTest_Empty_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_353a);
        string::ctor_0(t_1.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Empty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    55,
                );
                t_2.live()
            },
            GetTypeId_HeapSnapshotTest(),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                55,
            ),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                55,
            ),
            unique_ptr_353a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotTest_Empty_Test>>(TestFactoryImpl::<
                    HeapSnapshotTest_Empty_Test,
                >::internal_new_4b96e(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTest_Empty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotTest::dtor(this as *mut HeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_StringTableRootsAreWeak_Test {
    pub base: HeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_StringTableRootsAreWeak_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTest_StringTableRootsAreWeak_Test),
    pub delete: unsafe fn(*mut HeapSnapshotTest_StringTableRootsAreWeak_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotTest_StringTableRootsAreWeak_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotTest_StringTableRootsAreWeak_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotTest_StringTableRootsAreWeak_Test),
    pub Setup: unsafe fn(*mut HeapSnapshotTest_StringTableRootsAreWeak_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotTest_StringTableRootsAreWeak_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTest_StringTableRootsAreWeak_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTest_StringTableRootsAreWeak_Test_vtable {
        destroy: HeapSnapshotTest_StringTableRootsAreWeak_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotTest_StringTableRootsAreWeak_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotTest_StringTableRootsAreWeak_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotTest_StringTableRootsAreWeak_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotTest::ctor(this as *mut HeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotTest_StringTableRootsAreWeak_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let snapshot = HeapSnapshotTest::TakeHeapSnapshot(this as *mut HeapSnapshotTest);
        let string_table_entry = HeapSnapshot::gc_subroot(snapshot, root::kStringTable) as *const HeapEntry;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"string_table_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const string_table_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_i32_i32(
                &raw mut gtest_ar,
                c"string_table_entry->children_count()".as_ptr(),
                c"0".as_ptr(),
                &HeapEntry::children_count(string_table_entry),
                &0,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        // All edges from the string table should be weak.
        let mut i: i32 = 0;
        while i < HeapEntry::children_count(string_table_entry) {
            let edge = HeapEntry::child_const(string_table_entry, i);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                    &raw mut gtest_ar,
                    c"HeapGraphEdge::kWeak".as_ptr(),
                    c"edge->type()".as_ptr(),
                    &HeapGraphEdge::kWeak,
                    &HeapGraphEdge::type_(edge),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            72,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static HeapSnapshotTest_StringTableRootsAreWeak_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotTest_StringTableRootsAreWeak_Test_test_info_() {
    *HeapSnapshotTest_StringTableRootsAreWeak_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_75a5);
        string::ctor_0(t_1.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StringTableRootsAreWeak".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    63,
                );
                t_2.live()
            },
            GetTypeId_HeapSnapshotTest(),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                63,
            ),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                63,
            ),
            unique_ptr_75a5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotTest_StringTableRootsAreWeak_Test>>(
                    TestFactoryImpl::<HeapSnapshotTest_StringTableRootsAreWeak_Test>::internal_new_53ce4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTest_StringTableRootsAreWeak_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotTest::dtor(this as *mut HeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_PositionOnSharedFunctionInfo_Test {
    pub base: HeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_PositionOnSharedFunctionInfo_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTest_PositionOnSharedFunctionInfo_Test),
    pub delete: unsafe fn(*mut HeapSnapshotTest_PositionOnSharedFunctionInfo_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotTest_PositionOnSharedFunctionInfo_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotTest_PositionOnSharedFunctionInfo_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotTest_PositionOnSharedFunctionInfo_Test),
    pub Setup:
        unsafe fn(*mut HeapSnapshotTest_PositionOnSharedFunctionInfo_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotTest_PositionOnSharedFunctionInfo_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTest_PositionOnSharedFunctionInfo_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTest_PositionOnSharedFunctionInfo_Test_vtable {
        destroy: HeapSnapshotTest_PositionOnSharedFunctionInfo_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotTest_PositionOnSharedFunctionInfo_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotTest_PositionOnSharedFunctionInfo_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotTest_PositionOnSharedFunctionInfo_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotTest::ctor(this as *mut HeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotTest_PositionOnSharedFunctionInfo_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"globalThis.lazy = function lazy(x) { return x - 1; }\nglobalThis.compiled = function compiled(x) { ()=>x; return x + 1; }\ncompiled(1)".as_ptr());
        let snapshot = HeapSnapshotTest::TakeHeapSnapshot(this as *mut HeapSnapshotTest);
        let mut compiled: *const HeapEntry = std::ptr::null::<HeapEntry>();
        let mut lazy: *const HeapEntry = std::ptr::null::<HeapEntry>();
        let range_1 = HeapSnapshot::entries(snapshot);
        let mut begin_1 = __Cr_deque_04573::<HeapEntry>::__Cr_begin_a401d::<12>(range_1);
        let end_1 = __Cr_deque_04573::<HeapEntry>::__Cr_end_062c3::<12>(range_1);
        while !__Cr_op_eq_T_T_4611b::<HeapEntry>(begin_1, end_1) {
            let entry = begin_1.op_deref() as *const HeapEntry;
            if HeapEntry::type_(entry) == HeapEntry::kClosure {
                if strcmp(HeapEntry::name(entry), c"compiled".as_ptr()) == 0 {
                    compiled = entry;
                } else if strcmp(HeapEntry::name(entry), c"lazy".as_ptr()) == 0 {
                    lazy = entry;
                }
            }
            __deque_iterator_HeapEntry_f72d::__Cr_op_inc_f0405::<12>(&raw mut begin_1);
        }
        rt::check!(!compiled.is_null(), V8_Fatal, c"(compiled) != nullptr");
        rt::check!(!lazy.is_null(), V8_Fatal, c"(lazy) != nullptr");
        // Find references to shared function info.
        let compiled_sfi_edge = GetNamedEdge(compiled, c"shared".as_ptr());
        rt::check!(!compiled_sfi_edge.is_null(), V8_Fatal, c"(compiled_sfi_edge) != nullptr");
        let compiled_sfi = HeapGraphEdge::to(compiled_sfi_edge) as *const HeapEntry;
        let lazy_sfi_edge = GetNamedEdge(lazy, c"shared".as_ptr());
        rt::check!(!lazy_sfi_edge.is_null(), V8_Fatal, c"(lazy_sfi_edge) != nullptr");
        let lazy_sfi = HeapGraphEdge::to(lazy_sfi_edge) as *const HeapEntry;
        // Check that start_position and end_position edges exist on compiled_sfi.
        let mut start_position = GetIntEdge(compiled_sfi, c"start_position".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    start_position.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        111,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"start_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"92".as_ptr(),
                c"start_position.value()".as_ptr(),
                &92,
                __Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut start_position),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        112,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let mut end_position = GetIntEdge(compiled_sfi, c"end_position".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    end_position.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        115,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"end_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"120".as_ptr(),
                c"end_position.value()".as_ptr(),
                &120,
                __Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut end_position),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        116,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        let mut lazy_start_position = GetIntEdge(lazy_sfi, c"start_position".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    lazy_start_position.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_18, string);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        120,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"lazy_start_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"31".as_ptr(),
                c"lazy_start_position.value()".as_ptr(),
                &31,
                __Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut lazy_start_position),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        let mut lazy_end_position = GetIntEdge(lazy_sfi, c"end_position".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    lazy_end_position.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, string);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        124,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"lazy_end_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"52".as_ptr(),
                c"lazy_end_position.value()".as_ptr(),
                &52,
                __Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut lazy_end_position),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        125,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
    }
}

pub static HeapSnapshotTest_PositionOnSharedFunctionInfo_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotTest_PositionOnSharedFunctionInfo_Test_test_info_() {
    *HeapSnapshotTest_PositionOnSharedFunctionInfo_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a44e);
        string::ctor_0(t_1.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PositionOnSharedFunctionInfo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    78,
                );
                t_2.live()
            },
            GetTypeId_HeapSnapshotTest(),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                78,
            ),
            unique_ptr_a44e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotTest_PositionOnSharedFunctionInfo_Test>>(
                    TestFactoryImpl::<HeapSnapshotTest_PositionOnSharedFunctionInfo_Test>::internal_new_09fe7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTest_PositionOnSharedFunctionInfo_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotTest::dtor(this as *mut HeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_ContextGroupingByScopeInfo_Test {
    pub base: HeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_ContextGroupingByScopeInfo_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTest_ContextGroupingByScopeInfo_Test),
    pub delete: unsafe fn(*mut HeapSnapshotTest_ContextGroupingByScopeInfo_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotTest_ContextGroupingByScopeInfo_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotTest_ContextGroupingByScopeInfo_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotTest_ContextGroupingByScopeInfo_Test),
    pub Setup:
        unsafe fn(*mut HeapSnapshotTest_ContextGroupingByScopeInfo_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotTest_ContextGroupingByScopeInfo_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTest_ContextGroupingByScopeInfo_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTest_ContextGroupingByScopeInfo_Test_vtable {
        destroy: HeapSnapshotTest_ContextGroupingByScopeInfo_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotTest_ContextGroupingByScopeInfo_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotTest_ContextGroupingByScopeInfo_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotTest_ContextGroupingByScopeInfo_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotTest::ctor(this as *mut HeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotTest_ContextGroupingByScopeInfo_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"function factory() {\n  let x = 1;\n  return function closure() { return x; };\n}\nglobalThis.f1 = factory();\nglobalThis.f2 = factory();\n".as_ptr());
        let snapshot = HeapSnapshotTest::TakeHeapSnapshot(this as *mut HeapSnapshotTest);
        let mut closure: *const HeapEntry = std::ptr::null::<HeapEntry>();
        let range_1 = HeapSnapshot::entries(snapshot);
        let mut begin_1 = __Cr_deque_04573::<HeapEntry>::__Cr_begin_a401d::<12>(range_1);
        let end_1 = __Cr_deque_04573::<HeapEntry>::__Cr_end_062c3::<12>(range_1);
        while !__Cr_op_eq_T_T_4611b::<HeapEntry>(begin_1, end_1) {
            let entry = begin_1.op_deref() as *const HeapEntry;
            if HeapEntry::type_(entry) == HeapEntry::kClosure
                && strcmp(HeapEntry::name(entry), c"closure".as_ptr()) == 0
            {
                closure = entry;
                break;
            }
            __deque_iterator_HeapEntry_f72d::__Cr_op_inc_f0405::<12>(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"closure".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const closure,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let context_edge = GetNamedEdge(closure, c"context".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"context_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const context_edge,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        149,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        let context_entry = HeapGraphEdge::to(context_edge) as *const HeapEntry;
        let scope_info_edge = GetNamedEdge(context_entry, c"scope_info".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"scope_info_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const scope_info_edge,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        let scope_info_entry = HeapGraphEdge::to(scope_info_edge) as *const HeapEntry;
        rt::local!(expected_name, [i8; 100]);
        rt::snprintf(
            expected_name as *mut i8,
            size_of::<[i8; 100]>(),
            c"system / Context / scope @%u".as_ptr(),
            rt::va!(HeapEntry::id(scope_info_entry)),
        );
        let mut count: i32 = 0;
        let range_2 = HeapSnapshot::entries(snapshot);
        let mut begin_2 = __Cr_deque_04573::<HeapEntry>::__Cr_begin_a401d::<12>(range_2);
        let end_2 = __Cr_deque_04573::<HeapEntry>::__Cr_end_062c3::<12>(range_2);
        while !__Cr_op_eq_T_T_4611b::<HeapEntry>(begin_2, end_2) {
            let entry = begin_2.op_deref() as *const HeapEntry;
            if strcmp(HeapEntry::name(entry), expected_name as *const i8) == 0 {
                count = count.wrapping_add(1);
            }
            __deque_iterator_HeapEntry_f72d::__Cr_op_inc_f0405::<12>(&raw mut begin_2);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"count".as_ptr(), c"2".as_ptr(), &raw const count, &2);
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static HeapSnapshotTest_ContextGroupingByScopeInfo_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotTest_ContextGroupingByScopeInfo_Test_test_info_() {
    *HeapSnapshotTest_ContextGroupingByScopeInfo_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_78ad_078ad);
        string::ctor_0(t_1.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ContextGroupingByScopeInfo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    128,
                );
                t_2.live()
            },
            GetTypeId_HeapSnapshotTest(),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                128,
            ),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                128,
            ),
            __Cr_unique_ptr_78ad_078ad::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotTest_ContextGroupingByScopeInfo_Test>>(
                    TestFactoryImpl::<HeapSnapshotTest_ContextGroupingByScopeInfo_Test>::internal_new_b6bbd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTest_ContextGroupingByScopeInfo_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotTest::dtor(this as *mut HeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_ScopeInfoProperties_Test {
    pub base: HeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_ScopeInfoProperties_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTest_ScopeInfoProperties_Test),
    pub delete: unsafe fn(*mut HeapSnapshotTest_ScopeInfoProperties_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotTest_ScopeInfoProperties_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotTest_ScopeInfoProperties_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotTest_ScopeInfoProperties_Test),
    pub Setup: unsafe fn(*mut HeapSnapshotTest_ScopeInfoProperties_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotTest_ScopeInfoProperties_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTest_ScopeInfoProperties_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTest_ScopeInfoProperties_Test_vtable {
        destroy: HeapSnapshotTest_ScopeInfoProperties_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotTest_ScopeInfoProperties_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotTest_ScopeInfoProperties_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotTest_ScopeInfoProperties_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotTest::ctor(this as *mut HeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotTest_ScopeInfoProperties_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"globalThis.f = function f_func(a, b) {\n  let x = a + b;\n  globalThis.g = function g_func(p1) { return x + p1; };\n}\nf(1, 2);\ng(3);".as_ptr());
        let snapshot = HeapSnapshotTest::TakeHeapSnapshot(this as *mut HeapSnapshotTest);
        let mut g_closure: *const HeapEntry = std::ptr::null::<HeapEntry>();
        let mut f_closure: *const HeapEntry = std::ptr::null::<HeapEntry>();
        let range_1 = HeapSnapshot::entries(snapshot);
        let mut begin_1 = __Cr_deque_04573::<HeapEntry>::__Cr_begin_a401d::<12>(range_1);
        let end_1 = __Cr_deque_04573::<HeapEntry>::__Cr_end_062c3::<12>(range_1);
        while !__Cr_op_eq_T_T_4611b::<HeapEntry>(begin_1, end_1) {
            let entry = begin_1.op_deref() as *const HeapEntry;
            if HeapEntry::type_(entry) == HeapEntry::kClosure {
                if strcmp(HeapEntry::name(entry), c"g_func".as_ptr()) == 0 {
                    g_closure = entry;
                } else if strcmp(HeapEntry::name(entry), c"f_func".as_ptr()) == 0 {
                    f_closure = entry;
                }
            }
            __deque_iterator_HeapEntry_f72d::__Cr_op_inc_f0405::<12>(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"g_closure".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const g_closure,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        191,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"f_closure".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const f_closure,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        192,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        // Check g_func's ScopeInfo
        let sfi_edge = GetNamedEdge(g_closure, c"shared".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"sfi_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const sfi_edge,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        197,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        let sfi = HeapGraphEdge::to(sfi_edge) as *const HeapEntry;
        let scope_info_edge = GetNamedEdge(sfi, c"name_or_scope_info".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"scope_info_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const scope_info_edge,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        202,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
        let scope_info = HeapGraphEdge::to(scope_info_edge) as *const HeapEntry;
        let mut scope_type = GetIntEdge(scope_info, c"scope_type".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    scope_type.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        206,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scope_type.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ScopeType_i32(
                &raw mut gtest_ar,
                c"v8::internal::FUNCTION_SCOPE".as_ptr(),
                c"scope_type.value()".as_ptr(),
                &FUNCTION_SCOPE,
                __Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut scope_type),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        207,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        let scope_type_name_edge = GetNamedEdge(scope_info, c"scope_type_name".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"scope_type_name_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const scope_type_name_edge,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        211,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTREQ(
                &raw mut gtest_ar,
                c"\"FUNCTION_SCOPE\"".as_ptr(),
                c"scope_type_name_edge->to()->name()".as_ptr(),
                c"FUNCTION_SCOPE".as_ptr(),
                HeapEntry::name(HeapGraphEdge::to(scope_type_name_edge)),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        212,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        let mut scope_id = GetIntEdge(scope_info, c"scope_id".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    scope_id.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_29, string);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_28.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        215,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_29.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scope_id.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_29.live()
                        }),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
                return;
            }
        }
        // scope id is the start position of that scope. So needs to be updated when
        // the script changes.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"88".as_ptr(),
                c"scope_id.value()".as_ptr(),
                &88,
                __Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut scope_id),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        218,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        let mut parameter_count = GetIntEdge(scope_info, c"parameter_count".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    parameter_count.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, string);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        222,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"parameter_count.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"parameter_count.value()".as_ptr(),
                &1,
                __Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut parameter_count),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        223,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        let mut start_position = GetIntEdge(scope_info, c"start_position".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    start_position.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_43, string);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_42.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        227,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_43.p(),
                                &raw const gtest_are_.assertion_result,
                                c"start_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_43.live()
                        }),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"88".as_ptr(),
                c"start_position.value()".as_ptr(),
                &88,
                __Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut start_position),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_44, Message);
                    rt::temp!(t_46, AssertHelper);
                    Message::ctor(t_44.p());
                    let a_45 = t_44.live() as *const Message;
                    AssertHelper::ctor(
                        t_46.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        228,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_46.live(), a_45);
                }
            }
        }
        let mut end_position = GetIntEdge(scope_info, c"end_position".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    end_position.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_47, Message);
                    rt::temp!(t_50, string);
                    rt::temp!(t_49, AssertHelper);
                    Message::ctor(t_47.p());
                    let a_48 = t_47.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_49.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        231,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_50.p(),
                                &raw const gtest_are_.assertion_result,
                                c"end_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_50.live()
                        }),
                    );
                    AssertHelper::op_assign(t_49.live(), a_48);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"111".as_ptr(),
                c"end_position.value()".as_ptr(),
                &111,
                __Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut end_position),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_51, Message);
                    rt::temp!(t_53, AssertHelper);
                    Message::ctor(t_51.p());
                    let a_52 = t_51.live() as *const Message;
                    AssertHelper::ctor(
                        t_53.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        232,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_53.live(), a_52);
                }
            }
        }
        let mut context_local_count = GetIntEdge(scope_info, c"context_local_count".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    context_local_count.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_54, Message);
                    rt::temp!(t_57, string);
                    rt::temp!(t_56, AssertHelper);
                    Message::ctor(t_54.p());
                    let a_55 = t_54.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_56.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        236,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_57.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context_local_count.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_57.live()
                        }),
                    );
                    AssertHelper::op_assign(t_56.live(), a_55);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"context_local_count.value()".as_ptr(),
                &0,
                __Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut context_local_count),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        237,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        // Check outer_scope_info points from g's ScopeInfo to f's ScopeInfo
        let f_sfi_edge = GetNamedEdge(f_closure, c"shared".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"f_sfi_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const f_sfi_edge,
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
                return;
            }
        }
        let f_scope_info =
            HeapGraphEdge::to(GetNamedEdge(HeapGraphEdge::to(f_sfi_edge), c"name_or_scope_info".as_ptr()))
                as *const HeapEntry;
        let outer_edge = GetNamedEdge(scope_info, c"outer_scope_info".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer_edge,
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = t_64.live() as *const Message;
                    AssertHelper::ctor(
                        t_66.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        247,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_1ea39::<HeapEntry>(
                &raw mut gtest_ar,
                c"f_scope_info".as_ptr(),
                c"outer_edge->to()".as_ptr(),
                &raw const f_scope_info,
                &HeapGraphEdge::to(outer_edge),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_67, Message);
                    rt::temp!(t_69, AssertHelper);
                    Message::ctor(t_67.p());
                    let a_68 = t_67.live() as *const Message;
                    AssertHelper::ctor(
                        t_69.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        248,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_69.live(), a_68);
                }
            }
        }
        // Check f_func's ScopeInfo
        let sfi_edge = GetNamedEdge(f_closure, c"shared".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"sfi_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const sfi_edge,
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_70, Message);
                    rt::temp!(t_72, AssertHelper);
                    Message::ctor(t_70.p());
                    let a_71 = t_70.live() as *const Message;
                    AssertHelper::ctor(
                        t_72.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        254,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_72.live(), a_71);
                }
                return;
            }
        }
        let sfi = HeapGraphEdge::to(sfi_edge) as *const HeapEntry;
        let scope_info_edge = GetNamedEdge(sfi, c"name_or_scope_info".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"scope_info_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const scope_info_edge,
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_73, Message);
                    rt::temp!(t_75, AssertHelper);
                    Message::ctor(t_73.p());
                    let a_74 = t_73.live() as *const Message;
                    AssertHelper::ctor(
                        t_75.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_75.live(), a_74);
                }
                return;
            }
        }
        let scope_info = HeapGraphEdge::to(scope_info_edge) as *const HeapEntry;
        let mut scope_type = GetIntEdge(scope_info, c"scope_type".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    scope_type.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_76, Message);
                    rt::temp!(t_79, string);
                    rt::temp!(t_78, AssertHelper);
                    Message::ctor(t_76.p());
                    let a_77 = t_76.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_78.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        263,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_79.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scope_type.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_79.live()
                        }),
                    );
                    AssertHelper::op_assign(t_78.live(), a_77);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ScopeType_i32(
                &raw mut gtest_ar,
                c"v8::internal::FUNCTION_SCOPE".as_ptr(),
                c"scope_type.value()".as_ptr(),
                &FUNCTION_SCOPE,
                __Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut scope_type),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_80, Message);
                    rt::temp!(t_82, AssertHelper);
                    Message::ctor(t_80.p());
                    let a_81 = t_80.live() as *const Message;
                    AssertHelper::ctor(
                        t_82.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        264,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_82.live(), a_81);
                }
            }
        }
        let scope_type_name_edge = GetNamedEdge(scope_info, c"scope_type_name".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"scope_type_name_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const scope_type_name_edge,
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_83, Message);
                    rt::temp!(t_85, AssertHelper);
                    Message::ctor(t_83.p());
                    let a_84 = t_83.live() as *const Message;
                    AssertHelper::ctor(
                        t_85.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        268,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_85.live(), a_84);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTREQ(
                &raw mut gtest_ar,
                c"\"FUNCTION_SCOPE\"".as_ptr(),
                c"scope_type_name_edge->to()->name()".as_ptr(),
                c"FUNCTION_SCOPE".as_ptr(),
                HeapEntry::name(HeapGraphEdge::to(scope_type_name_edge)),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_86, Message);
                    rt::temp!(t_88, AssertHelper);
                    Message::ctor(t_86.p());
                    let a_87 = t_86.live() as *const Message;
                    AssertHelper::ctor(
                        t_88.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        269,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_88.live(), a_87);
                }
            }
        }
        let mut scope_id = GetIntEdge(scope_info, c"scope_id".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    scope_id.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_89, Message);
                    rt::temp!(t_92, string);
                    rt::temp!(t_91, AssertHelper);
                    Message::ctor(t_89.p());
                    let a_90 = t_89.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_91.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        272,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_92.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scope_id.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_92.live()
                        }),
                    );
                    AssertHelper::op_assign(t_91.live(), a_90);
                }
                return;
            }
        }
        // scope id is the start position of that scope. So needs to be updated when
        // the script changes.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"30".as_ptr(),
                c"scope_id.value()".as_ptr(),
                &30,
                __Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut scope_id),
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_93, Message);
                    rt::temp!(t_95, AssertHelper);
                    Message::ctor(t_93.p());
                    let a_94 = t_93.live() as *const Message;
                    AssertHelper::ctor(
                        t_95.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        275,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_95.live(), a_94);
                }
            }
        }
        let mut parameter_count = GetIntEdge(scope_info, c"parameter_count".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    parameter_count.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_96, Message);
                    rt::temp!(t_99, string);
                    rt::temp!(t_98, AssertHelper);
                    Message::ctor(t_96.p());
                    let a_97 = t_96.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_98.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        279,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_99.p(),
                                &raw const gtest_are_.assertion_result,
                                c"parameter_count.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_99.live()
                        }),
                    );
                    AssertHelper::op_assign(t_98.live(), a_97);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"parameter_count.value()".as_ptr(),
                &2,
                __Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut parameter_count),
            );
            let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_100, Message);
                    rt::temp!(t_102, AssertHelper);
                    Message::ctor(t_100.p());
                    let a_101 = t_100.live() as *const Message;
                    AssertHelper::ctor(
                        t_102.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        280,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_102.live(), a_101);
                }
            }
        }
        let mut start_position = GetIntEdge(scope_info, c"start_position".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    start_position.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_103, Message);
                    rt::temp!(t_106, string);
                    rt::temp!(t_105, AssertHelper);
                    Message::ctor(t_103.p());
                    let a_104 = t_103.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_105.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        284,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_106.p(),
                                &raw const gtest_are_.assertion_result,
                                c"start_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_106.live()
                        }),
                    );
                    AssertHelper::op_assign(t_105.live(), a_104);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"30".as_ptr(),
                c"start_position.value()".as_ptr(),
                &30,
                __Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut start_position),
            );
            let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_107, Message);
                    rt::temp!(t_109, AssertHelper);
                    Message::ctor(t_107.p());
                    let a_108 = t_107.live() as *const Message;
                    AssertHelper::ctor(
                        t_109.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        285,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_109.live(), a_108);
                }
            }
        }
        let mut end_position = GetIntEdge(scope_info, c"end_position".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    end_position.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_110, Message);
                    rt::temp!(t_113, string);
                    rt::temp!(t_112, AssertHelper);
                    Message::ctor(t_110.p());
                    let a_111 = t_110.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_112.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        288,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_113.p(),
                                &raw const gtest_are_.assertion_result,
                                c"end_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_113.live()
                        }),
                    );
                    AssertHelper::op_assign(t_112.live(), a_111);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"114".as_ptr(),
                c"end_position.value()".as_ptr(),
                &114,
                __Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut end_position),
            );
            let _gtest_ar_24 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_114, Message);
                    rt::temp!(t_116, AssertHelper);
                    Message::ctor(t_114.p());
                    let a_115 = t_114.live() as *const Message;
                    AssertHelper::ctor(
                        t_116.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        289,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_116.live(), a_115);
                }
            }
        }
        let mut context_local_count = GetIntEdge(scope_info, c"context_local_count".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    context_local_count.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_117, Message);
                    rt::temp!(t_120, string);
                    rt::temp!(t_119, AssertHelper);
                    Message::ctor(t_117.p());
                    let a_118 = t_117.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_119.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        293,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_120.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context_local_count.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_120.live()
                        }),
                    );
                    AssertHelper::op_assign(t_119.live(), a_118);
                }
                return;
            }
        }
    }
}

pub static HeapSnapshotTest_ScopeInfoProperties_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotTest_ScopeInfoProperties_Test_test_info_() {
    *HeapSnapshotTest_ScopeInfoProperties_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_bdf9);
            string::ctor_0(t_1.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"ScopeInfoProperties".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        170,
                    );
                    t_2.live()
                },
                GetTypeId_HeapSnapshotTest(),
                SuiteApiResolver::<HeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                    170,
                ),
                SuiteApiResolver::<HeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                    170,
                ),
                unique_ptr_bdf9::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotTest_ScopeInfoProperties_Test>>(
                        TestFactoryImpl::<HeapSnapshotTest_ScopeInfoProperties_Test>::internal_new_5fbe5(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl HeapSnapshotTest_ScopeInfoProperties_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotTest::dtor(this as *mut HeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnGC_Test {
    pub base: HeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnGC_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnGC_Test),
    pub delete: unsafe fn(*mut HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnGC_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnGC_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnGC_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnGC_Test),
    pub Setup: unsafe fn(
        *mut HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnGC_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnGC_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnGC_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnGC_Test_vtable {
        destroy: HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnGC_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnGC_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnGC_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnGC_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotTest::ctor(this as *mut HeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnGC_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<i32>::Set_i32(&raw mut (*v8_flags.p()).heap_snapshot_on_gc, 0);
        FlagValue::<*const i8>::Set_i8_ptr(&raw mut (*v8_flags.p()).heap_snapshot_path, c"/dev/null".as_ptr());
        let heap_profiler =
            Heap::heap_profiler(Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            no_stack_scanning,
            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
        );
        let _no_stack_scanning = rt::guard(no_stack_scanning);
        let tracked_address: usize;
        let tracked_id: u32;
        {
            let _scope =
                rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )));
            let tracked = Factory::NewJSObject(
                factory,
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                )),
                allocation_type::kYoung,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            );
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                std::ptr::null_mut::<Isolate>(),
            );
            tracked_address =
                HeapObject::address(tracked.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            tracked_id = HeapProfiler::GetSnapshotObjectId_DirectHandle_Object(
                heap_profiler,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(tracked),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_1477_54916(
                    &raw mut gtest_ar,
                    c"v8::HeapProfiler::kUnknownObjectId".as_ptr(),
                    c"tracked_id".as_ptr(),
                    HeapProfiler_kUnknownObjectId_.p(),
                    &raw const tracked_id,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            317,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_u32(
                    &raw mut gtest_ar,
                    c"tracked_id".as_ptr(),
                    c"heap_profiler->heap_object_map()->FindEntry(tracked_address)".as_ptr(),
                    &raw const tracked_id,
                    &HeapObjectsMap::FindEntry(HeapProfiler::heap_object_map(heap_profiler), tracked_address),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            319,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<Isolate>(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectsMap::ContainsEntryWithIdForTesting(
                    HeapProfiler::heap_object_map(heap_profiler),
                    tracked_id,
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, string);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        324,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap_profiler->heap_object_map()->ContainsEntryWithIdForTesting( tracked_id)"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"v8::HeapProfiler::kUnknownObjectId".as_ptr(),
                c"heap_profiler->heap_object_map()->FindEntry(tracked_address)".as_ptr(),
                HeapProfiler_kUnknownObjectId_.p(),
                &HeapObjectsMap::FindEntry(HeapProfiler::heap_object_map(heap_profiler), tracked_address),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        326,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnGC_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnGC_Test_test_info_() {
    *HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnGC_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d600);
        string::ctor_0(t_1.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RemovedObjectIsDroppedFromHeapObjectsMapOnGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    297,
                );
                t_2.live()
            },
            GetTypeId_HeapSnapshotTest(),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                297,
            ),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                297,
            ),
            unique_ptr_d600::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnGC_Test>,
                >(TestFactoryImpl::<
                    HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnGC_Test,
                >::internal_new_00493());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnGC_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotTest::dtor(this as *mut HeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshot_Test {
    pub base: HeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshot_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshot_Test),
    pub delete: unsafe fn(*mut HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshot_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshot_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshot_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshot_Test),
    pub Setup: unsafe fn(
        *mut HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshot_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshot_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshot_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshot_Test_vtable {
        destroy: HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshot_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshot_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshot_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshot_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotTest::ctor(this as *mut HeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshot_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let heap_profiler =
            Heap::heap_profiler(Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            no_stack_scanning,
            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
        );
        let _no_stack_scanning = rt::guard(no_stack_scanning);
        let tracked_address: usize;
        let tracked_id: u32;
        {
            let _scope =
                rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )));
            let tracked = Factory::NewJSObject(
                factory,
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                )),
                allocation_type::kYoung,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            );
            HeapSnapshotTest::TakeHeapSnapshot(this as *mut HeapSnapshotTest);
            tracked_address =
                HeapObject::address(tracked.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            tracked_id = HeapProfiler::GetSnapshotObjectId_DirectHandle_Object(
                heap_profiler,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(tracked),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_1477_54916(
                    &raw mut gtest_ar,
                    c"v8::HeapProfiler::kUnknownObjectId".as_ptr(),
                    c"tracked_id".as_ptr(),
                    HeapProfiler_kUnknownObjectId_.p(),
                    &raw const tracked_id,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            347,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_u32(
                    &raw mut gtest_ar,
                    c"tracked_id".as_ptr(),
                    c"heap_profiler->heap_object_map()->FindEntry(tracked_address)".as_ptr(),
                    &raw const tracked_id,
                    &HeapObjectsMap::FindEntry(HeapProfiler::heap_object_map(heap_profiler), tracked_address),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            349,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
        HeapSnapshotTest::TakeHeapSnapshot(this as *mut HeapSnapshotTest);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectsMap::ContainsEntryWithIdForTesting(
                    HeapProfiler::heap_object_map(heap_profiler),
                    tracked_id,
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, string);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        354,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap_profiler->heap_object_map()->ContainsEntryWithIdForTesting( tracked_id)"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"v8::HeapProfiler::kUnknownObjectId".as_ptr(),
                c"heap_profiler->heap_object_map()->FindEntry(tracked_address)".as_ptr(),
                HeapProfiler_kUnknownObjectId_.p(),
                &HeapObjectsMap::FindEntry(HeapProfiler::heap_object_map(heap_profiler), tracked_address),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        356,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshot_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshot_Test_test_info_() {
    *HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshot_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_efa2);
        string::ctor_0(t_1.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    330,
                );
                t_2.live()
            },
            GetTypeId_HeapSnapshotTest(),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                330,
            ),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                330,
            ),
            unique_ptr_efa2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshot_Test>,
                >(TestFactoryImpl::<
                    HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshot_Test,
                >::internal_new_493e8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTest_RemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshot_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotTest::dtor(this as *mut HeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_StringProperties_Test {
    pub base: HeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_StringProperties_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTest_StringProperties_Test),
    pub delete: unsafe fn(*mut HeapSnapshotTest_StringProperties_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotTest_StringProperties_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotTest_StringProperties_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotTest_StringProperties_Test),
    pub Setup: unsafe fn(*mut HeapSnapshotTest_StringProperties_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotTest_StringProperties_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTest_StringProperties_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTest_StringProperties_Test_vtable {
        destroy: HeapSnapshotTest_StringProperties_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotTest_StringProperties_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotTest_StringProperties_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotTest_StringProperties_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotTest::ctor(this as *mut HeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotTest_StringProperties_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<u32>::Set_u32(&raw mut (*v8_flags.p()).heap_snapshot_string_limit, 512);
        // Re-initialize StringsStorage to pick up the new flag value.
        HeapProfiler::DeleteAllSnapshots(Heap::heap_profiler(Isolate::heap(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ))));
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let one_byte_str = FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            factory as *mut FactoryBase<Factory>,
            c"abc".as_ptr(),
            allocation_type::kYoung,
        );
        let mut two_byte_chars: [u16; 4] = [b'a' as u16, b'b' as u16, b'c' as u16, 0x1234];
        let two_byte_str = Factory::NewStringFromTwoByte(
            factory,
            base_Vector_d161b::<u16>::new_T_usize(
                &raw mut two_byte_chars as *const u16,
                rt::len(&raw const two_byte_chars),
            ),
            allocation_type::kYoung,
        )
        .ToHandleChecked();
        rt::local!(long_chars, vector_JsType);
        vector_JsType::__Cr_ctor_usize_T_653eb(long_chars, 600, &b'a');
        let _long_chars = rt::guard(long_chars);
        let truncated_str = FactoryBase::<Factory>::internal_NewStringFromOneByte_Vector_const_u8_AllocationType_8cc15(
            factory as *mut FactoryBase<Factory>,
            base_Vector_d161b::<u8>::new_T_usize(vector_JsType::data(long_chars), vector_JsType::size(long_chars)),
            allocation_type::kYoung,
        )
        .ToHandleChecked();
        rt::local!(cons_chars_a, vector_JsType);
        vector_JsType::__Cr_ctor_usize_T_653eb(cons_chars_a, 100, &b'a');
        let _cons_chars_a = rt::guard(cons_chars_a);
        rt::local!(cons_chars_b, vector_JsType);
        vector_JsType::__Cr_ctor_usize_T_653eb(cons_chars_b, 100, &b'b');
        let _cons_chars_b = rt::guard(cons_chars_b);
        let cons_part_a = FactoryBase::<Factory>::internal_NewStringFromOneByte_Vector_const_u8_AllocationType_8cc15(
            factory as *mut FactoryBase<Factory>,
            base_Vector_d161b::<u8>::new_T_usize(vector_JsType::data(cons_chars_a), vector_JsType::size(cons_chars_a)),
            allocation_type::kYoung,
        )
        .ToHandleChecked();
        let cons_part_b = FactoryBase::<Factory>::internal_NewStringFromOneByte_Vector_const_u8_AllocationType_8cc15(
            factory as *mut FactoryBase<Factory>,
            base_Vector_d161b::<u8>::new_T_usize(vector_JsType::data(cons_chars_b), vector_JsType::size(cons_chars_b)),
            allocation_type::kYoung,
        )
        .ToHandleChecked();
        let cons_str = FactoryBase::<Factory>::internal_NewConsString_Handle_Handle_String__Handle_String__AllocationType_81_5233d(factory as *mut FactoryBase<Factory>, cons_part_a, cons_part_b, allocation_type::kYoung).ToHandleChecked();
        let sliced_parent = FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            factory as *mut FactoryBase<Factory>,
            c"abcdefghijklmnopqrstuvwxyz".as_ptr(),
            allocation_type::kYoung,
        );
        let sliced_str = Factory::NewProperSubString(
            factory,
            DirectHandle::<String_>::internal_new_T_674_f08ef(sliced_parent),
            2,
            17,
        );
        let snapshot = HeapSnapshotTest::TakeHeapSnapshot(this as *mut HeapSnapshotTest);
        let one_byte = GetEntryFor_Tagged_HeapObject(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            snapshot,
            one_byte_str.internal_op_deref_const_a21ff().base,
        );
        let two_byte = GetEntryFor_Tagged_HeapObject(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            snapshot,
            two_byte_str.internal_op_deref_const_a21ff().base,
        );
        let truncated = GetEntryFor_Tagged_HeapObject(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            snapshot,
            truncated_str.internal_op_deref_const_a21ff().base,
        );
        let cons = GetEntryFor_Tagged_HeapObject(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            snapshot,
            cons_str.internal_op_deref_const_a21ff().base,
        );
        let sliced = GetEntryFor_Tagged_HeapObject(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            snapshot,
            sliced_str.internal_op_deref_const_a21ff().base,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"one_byte".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const one_byte,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        411,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_optional_i32(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"GetIntEdge(one_byte, \"length\")".as_ptr(),
                &3,
                &GetIntEdge(one_byte, c"length".as_ptr()),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        412,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    GetBoolEdge(one_byte, c"truncated".as_ptr()).base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, string);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        413,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"GetBoolEdge(one_byte, \"truncated\").has_value()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    GetIntEdge(one_byte, c"hash".as_ptr()).base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, string);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        414,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"GetIntEdge(one_byte, \"hash\").has_value()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    GetBoolEdge(one_byte, c"two_byte_representation".as_ptr())
                        .base
                        .base
                        .base
                        .base
                        .base
                        .__Cr_has_value_const_bef97(),
                ),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_18, string);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        415,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"GetBoolEdge(one_byte, \"two_byte_representation\").has_value()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"two_byte".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const two_byte,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        417,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_optional_i32(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"GetIntEdge(two_byte, \"length\")".as_ptr(),
                &4,
                &GetIntEdge(two_byte, c"length".as_ptr()),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        418,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    GetIntEdge(two_byte, c"hash".as_ptr()).base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        419,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"GetIntEdge(two_byte, \"hash\").has_value()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(*__Cr_optional_15d95::<bool>::__Cr_value_35947(
                    &mut GetBoolEdge(two_byte, c"two_byte_representation".as_ptr()),
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        420,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"GetBoolEdge(two_byte, \"two_byte_representation\").value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"truncated".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const truncated,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor(
                        t_35.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        422,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_optional_i32(
                &raw mut gtest_ar,
                c"600".as_ptr(),
                c"GetIntEdge(truncated, \"length\")".as_ptr(),
                &600,
                &GetIntEdge(truncated, c"length".as_ptr()),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor(
                        t_38.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        423,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(*__Cr_optional_15d95::<bool>::__Cr_value_35947(
                    &mut GetBoolEdge(truncated, c"truncated".as_ptr()),
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_39, Message);
                    rt::temp!(t_42, string);
                    rt::temp!(t_41, AssertHelper);
                    Message::ctor(t_39.p());
                    let a_40 = t_39.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_41.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        424,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_42.p(),
                                &raw const gtest_are_.assertion_result,
                                c"GetBoolEdge(truncated, \"truncated\").value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_42.live()
                        }),
                    );
                    AssertHelper::op_assign(t_41.live(), a_40);
                }
            }
        }
        let mut hash = GetIntEdge(truncated, c"hash".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    hash.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_46, string);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        426,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_46.p(),
                                &raw const gtest_are_.assertion_result,
                                c"hash.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_46.live()
                        }),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"static_cast<int>(truncated_str->EnsureHash())".as_ptr(),
                c"hash.value()".as_ptr(),
                &(Name::EnsureHash(truncated_str.internal_op_arrow_const_e867b().op_arrow() as *mut Name) as i32),
                __Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut hash),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_47, Message);
                    rt::temp!(t_49, AssertHelper);
                    Message::ctor(t_47.p());
                    let a_48 = t_47.live() as *const Message;
                    AssertHelper::ctor(
                        t_49.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        427,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_49.live(), a_48);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"512u".as_ptr(),
                c"strlen(truncated->name())".as_ptr(),
                &512,
                &rt::strlen(HeapEntry::name(truncated)),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_50, Message);
                    rt::temp!(t_52, AssertHelper);
                    Message::ctor(t_50.p());
                    let a_51 = t_50.live() as *const Message;
                    AssertHelper::ctor(
                        t_52.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        428,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_52.live(), a_51);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"cons".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const cons,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor(
                        t_55.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        430,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_optional_i32(
                &raw mut gtest_ar,
                c"200".as_ptr(),
                c"GetIntEdge(cons, \"length\")".as_ptr(),
                &200,
                &GetIntEdge(cons, c"length".as_ptr()),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_56, Message);
                    rt::temp!(t_58, AssertHelper);
                    Message::ctor(t_56.p());
                    let a_57 = t_56.live() as *const Message;
                    AssertHelper::ctor(
                        t_58.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        431,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_58.live(), a_57);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    GetIntEdge(cons, c"hash".as_ptr()).base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_59, Message);
                    rt::temp!(t_62, string);
                    rt::temp!(t_61, AssertHelper);
                    Message::ctor(t_59.p());
                    let a_60 = t_59.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_61.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        432,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_62.p(),
                                &raw const gtest_are_.assertion_result,
                                c"GetIntEdge(cons, \"hash\").has_value()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_62.live()
                        }),
                    );
                    AssertHelper::op_assign(t_61.live(), a_60);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"HeapEntry::kConsString".as_ptr(),
                c"cons->type()".as_ptr(),
                &HeapEntry::kConsString,
                &HeapEntry::type_(cons),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_63, Message);
                    rt::temp!(t_65, AssertHelper);
                    Message::ctor(t_63.p());
                    let a_64 = t_63.live() as *const Message;
                    AssertHelper::ctor(
                        t_65.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        433,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_65.live(), a_64);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HasNamedEdge(cons, c"first".as_ptr())),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_66, Message);
                    rt::temp!(t_69, string);
                    rt::temp!(t_68, AssertHelper);
                    Message::ctor(t_66.p());
                    let a_67 = t_66.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_68.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        434,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_69.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasNamedEdge(*cons, \"first\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_69.live()
                        }),
                    );
                    AssertHelper::op_assign(t_68.live(), a_67);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HasNamedEdge(cons, c"second".as_ptr())),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_70, Message);
                    rt::temp!(t_73, string);
                    rt::temp!(t_72, AssertHelper);
                    Message::ctor(t_70.p());
                    let a_71 = t_70.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_72.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        435,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_73.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasNamedEdge(*cons, \"second\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_73.live()
                        }),
                    );
                    AssertHelper::op_assign(t_72.live(), a_71);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"sliced".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const sliced,
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_74, Message);
                    rt::temp!(t_76, AssertHelper);
                    Message::ctor(t_74.p());
                    let a_75 = t_74.live() as *const Message;
                    AssertHelper::ctor(
                        t_76.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        437,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_76.live(), a_75);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_optional_i32(
                &raw mut gtest_ar,
                c"15".as_ptr(),
                c"GetIntEdge(sliced, \"length\")".as_ptr(),
                &15,
                &GetIntEdge(sliced, c"length".as_ptr()),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_77, Message);
                    rt::temp!(t_79, AssertHelper);
                    Message::ctor(t_77.p());
                    let a_78 = t_77.live() as *const Message;
                    AssertHelper::ctor(
                        t_79.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        438,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_79.live(), a_78);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    GetIntEdge(sliced, c"hash".as_ptr()).base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: false,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_80, Message);
                    rt::temp!(t_83, string);
                    rt::temp!(t_82, AssertHelper);
                    Message::ctor(t_80.p());
                    let a_81 = t_80.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_82.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        439,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_83.p(),
                                &raw const gtest_are_.assertion_result,
                                c"GetIntEdge(sliced, \"hash\").has_value()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_83.live()
                        }),
                    );
                    AssertHelper::op_assign(t_82.live(), a_81);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"HeapEntry::kSlicedString".as_ptr(),
                c"sliced->type()".as_ptr(),
                &HeapEntry::kSlicedString,
                &HeapEntry::type_(sliced),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_84, Message);
                    rt::temp!(t_86, AssertHelper);
                    Message::ctor(t_84.p());
                    let a_85 = t_84.live() as *const Message;
                    AssertHelper::ctor(
                        t_86.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        440,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_86.live(), a_85);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HasNamedEdge(sliced, c"parent".as_ptr())),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_87, Message);
                    rt::temp!(t_90, string);
                    rt::temp!(t_89, AssertHelper);
                    Message::ctor(t_87.p());
                    let a_88 = t_87.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_89.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        441,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_90.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasNamedEdge(*sliced, \"parent\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_90.live()
                        }),
                    );
                    AssertHelper::op_assign(t_89.live(), a_88);
                }
            }
        }
    }
}

pub static HeapSnapshotTest_StringProperties_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotTest_StringProperties_Test_test_info_() {
    *HeapSnapshotTest_StringProperties_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_14ff);
            string::ctor_0(t_1.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"StringProperties".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        359,
                    );
                    t_2.live()
                },
                GetTypeId_HeapSnapshotTest(),
                SuiteApiResolver::<HeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                    359,
                ),
                SuiteApiResolver::<HeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                    359,
                ),
                unique_ptr_14ff::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotTest_StringProperties_Test>>(
                        TestFactoryImpl::<HeapSnapshotTest_StringProperties_Test>::internal_new_4832f(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl HeapSnapshotTest_StringProperties_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotTest::dtor(this as *mut HeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_SlicedStringOffset_Test {
    pub base: HeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_SlicedStringOffset_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTest_SlicedStringOffset_Test),
    pub delete: unsafe fn(*mut HeapSnapshotTest_SlicedStringOffset_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotTest_SlicedStringOffset_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotTest_SlicedStringOffset_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotTest_SlicedStringOffset_Test),
    pub Setup: unsafe fn(*mut HeapSnapshotTest_SlicedStringOffset_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotTest_SlicedStringOffset_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTest_SlicedStringOffset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTest_SlicedStringOffset_Test_vtable {
        destroy: HeapSnapshotTest_SlicedStringOffset_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotTest_SlicedStringOffset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotTest_SlicedStringOffset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotTest_SlicedStringOffset_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotTest::ctor(this as *mut HeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotTest_SlicedStringOffset_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !FlagValues::string_slices.to_bool() {
            return;
        }
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let parent = FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            factory as *mut FactoryBase<Factory>,
            c"abcdefghijklmnopqrstuvwxyz".as_ptr(),
            allocation_type::kYoung,
        );
        let sliced =
            Factory::NewProperSubString(factory, DirectHandle::<String_>::internal_new_T_674_f08ef(parent), 5, 20);
        let snapshot = HeapSnapshotTest::TakeHeapSnapshot(this as *mut HeapSnapshotTest);
        // The value of a sliced string can be reconstructed from its parent, offset
        // and length.
        let entry = GetEntryFor_Tagged_HeapObject(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            snapshot,
            sliced.internal_op_deref_const_a21ff().base,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        458,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"HeapEntry::kSlicedString".as_ptr(),
                c"entry->type()".as_ptr(),
                &HeapEntry::kSlicedString,
                &HeapEntry::type_(entry),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        459,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HasNamedEdge(entry, c"parent".as_ptr())),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, string);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        460,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasNamedEdge(*entry, \"parent\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_optional_i32(
                &raw mut gtest_ar,
                c"5".as_ptr(),
                c"GetIntEdge(entry, \"offset\")".as_ptr(),
                &5,
                &GetIntEdge(entry, c"offset".as_ptr()),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        461,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_optional_i32(
                &raw mut gtest_ar,
                c"15".as_ptr(),
                c"GetIntEdge(entry, \"length\")".as_ptr(),
                &15,
                &GetIntEdge(entry, c"length".as_ptr()),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        462,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static HeapSnapshotTest_SlicedStringOffset_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotTest_SlicedStringOffset_Test_test_info_() {
    *HeapSnapshotTest_SlicedStringOffset_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_115f);
            string::ctor_0(t_1.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SlicedStringOffset".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        444,
                    );
                    t_2.live()
                },
                GetTypeId_HeapSnapshotTest(),
                SuiteApiResolver::<HeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                    444,
                ),
                SuiteApiResolver::<HeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                    444,
                ),
                unique_ptr_115f::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotTest_SlicedStringOffset_Test>>(
                        TestFactoryImpl::<HeapSnapshotTest_SlicedStringOffset_Test>::internal_new_0e88b(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl HeapSnapshotTest_SlicedStringOffset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotTest::dtor(this as *mut HeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_ScriptName_Test {
    pub base: HeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_ScriptName_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTest_ScriptName_Test),
    pub delete: unsafe fn(*mut HeapSnapshotTest_ScriptName_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotTest_ScriptName_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotTest_ScriptName_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotTest_ScriptName_Test),
    pub Setup: unsafe fn(*mut HeapSnapshotTest_ScriptName_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotTest_ScriptName_Test_VTABLE: rt::Const<(rt::VTable<HeapSnapshotTest_ScriptName_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapSnapshotTest_ScriptName_Test_vtable {
            destroy: HeapSnapshotTest_ScriptName_Test::dtor,
            delete: |p0| unsafe {
                HeapSnapshotTest_ScriptName_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HeapSnapshotTest_ScriptName_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HeapSnapshotTest_ScriptName_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotTest::ctor(this as *mut HeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotTest_ScriptName_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
        ));
        let context =
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>);
        // 1. Anonymous script
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"const anonymous_script_var = 1;".as_ptr(),
        );
        // 2. Named script
        let source = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"const named_script_var = 2;".as_ptr(),
        );
        let origin_url = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"foo.js".as_ptr(),
        );
        let v8_script = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::CompileWithOrigin(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            source,
            origin_url,
            false,
        );
        __ignore_type::op_assign::<MaybeLocal<crate::include::v8_value::Value>>(
            ignore_.p(),
            &Script::Run(Local::<Script>::op_arrow(&raw const v8_script), context),
        );
        // Extract the internal Script object for the named script.
        let fun = Utils::v8_OpenHandle_Script_ptr_bool_5982f(Local::<Script>::op_deref(&raw const v8_script), false);
        let script_obj = Tagged_Object::new_TaggedImpl_1_usize(
            SharedFunctionInfo::script(JSFunction::shared(fun.internal_op_arrow_const_e867b().op_arrow()).op_arrow())
                .base,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsScript(script_obj)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        482,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsScript(script_obj)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let script = internal_Cast_Tagged_Object_SourceLocation_520_19179::<crate::src::objects::script::Script>(
            script_obj,
            SourceLocation::CurrentIfDebug(),
        );
        let snapshot = HeapSnapshotTest::TakeHeapSnapshot(this as *mut HeapSnapshotTest);
        // Verify the named Script entry in the snapshot.
        let entry = GetEntryFor_Tagged_HeapObject(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            snapshot,
            script.base,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        489,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"HeapEntry::kCode".as_ptr(),
                c"entry->type()".as_ptr(),
                &HeapEntry::kCode,
                &HeapEntry::type_(entry),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        490,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTREQ(
                &raw mut gtest_ar,
                c"\"system / Script / foo.js\"".as_ptr(),
                c"entry->name()".as_ptr(),
                c"system / Script / foo.js".as_ptr(),
                HeapEntry::name(entry),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        491,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        // Verify that at least one anonymous Script entry exists.
        let anonymous_entry = GetEntryByName(
            snapshot,
            c"system / Script".as_ptr(),
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"anonymous_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const anonymous_entry,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        496,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"HeapEntry::kCode".as_ptr(),
                c"anonymous_entry->type()".as_ptr(),
                &HeapEntry::kCode,
                &HeapEntry::type_(anonymous_entry),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        497,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
    }
}

pub static HeapSnapshotTest_ScriptName_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotTest_ScriptName_Test_test_info_() {
    *HeapSnapshotTest_ScriptName_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8ec5);
        string::ctor_0(t_1.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ScriptName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    465,
                );
                t_2.live()
            },
            GetTypeId_HeapSnapshotTest(),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                465,
            ),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                465,
            ),
            unique_ptr_8ec5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotTest_ScriptName_Test>>(TestFactoryImpl::<
                    HeapSnapshotTest_ScriptName_Test,
                >::internal_new_33381(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTest_ScriptName_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotTest::dtor(this as *mut HeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_LongScriptName_Test {
    pub base: HeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_LongScriptName_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTest_LongScriptName_Test),
    pub delete: unsafe fn(*mut HeapSnapshotTest_LongScriptName_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotTest_LongScriptName_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotTest_LongScriptName_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotTest_LongScriptName_Test),
    pub Setup: unsafe fn(*mut HeapSnapshotTest_LongScriptName_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotTest_LongScriptName_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTest_LongScriptName_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTest_LongScriptName_Test_vtable {
        destroy: HeapSnapshotTest_LongScriptName_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotTest_LongScriptName_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotTest_LongScriptName_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotTest_LongScriptName_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotTest::ctor(this as *mut HeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotTest_LongScriptName_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
        ));
        let context =
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>);
        // Set string limit to unlimited to allow very long names.
        FlagValue::<u32>::Set_u32(&raw mut (*v8_flags.p()).heap_snapshot_string_limit, 0);
        // Re-initialize StringsStorage to pick up the new flag value.
        HeapProfiler::DeleteAllSnapshots(Heap::heap_profiler(Isolate::heap(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ))));
        // Create a 5000-character script name.
        rt::local!(long_name_str, string);
        string::ctor_0_usize_i8_allocator_i8_ref_1051(long_name_str, 5000, b'a' as i8, rt::zeroed!(allocator<i8>));
        let _long_name_str = rt::guard(long_name_str);
        let source = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"const long_script_var = 3;".as_ptr(),
        );
        let origin_url = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            string::__Cr_c_str_const_e0295(long_name_str),
        );
        let v8_script = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::CompileWithOrigin(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            source,
            origin_url,
            false,
        );
        __ignore_type::op_assign::<MaybeLocal<crate::include::v8_value::Value>>(
            ignore_.p(),
            &Script::Run(Local::<Script>::op_arrow(&raw const v8_script), context),
        );
        // Extract the internal Script object.
        let fun = Utils::v8_OpenHandle_Script_ptr_bool_5982f(Local::<Script>::op_deref(&raw const v8_script), false);
        let script_obj = Tagged_Object::new_TaggedImpl_1_usize(
            SharedFunctionInfo::script(JSFunction::shared(fun.internal_op_arrow_const_e867b().op_arrow()).op_arrow())
                .base,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsScript(script_obj)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        520,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsScript(script_obj)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let script = internal_Cast_Tagged_Object_SourceLocation_520_19179::<crate::src::objects::script::Script>(
            script_obj,
            SourceLocation::CurrentIfDebug(),
        );
        let snapshot = HeapSnapshotTest::TakeHeapSnapshot(this as *mut HeapSnapshotTest);
        // Verify the Script entry in the snapshot.
        let entry = GetEntryFor_Tagged_HeapObject(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            snapshot,
            script.base,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        527,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"HeapEntry::kCode".as_ptr(),
                c"entry->type()".as_ptr(),
                &HeapEntry::kCode,
                &HeapEntry::type_(entry),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        528,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        // The name should start with the prefix, but be truncated to 4095 characters.
        rt::local!(expected_prefix, string);
        string::ctor_0(expected_prefix, c"system / Script / ".as_ptr(), rt::zeroed!(allocator<i8>));
        let _expected_prefix = rt::guard(expected_prefix);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strncmp(entry->name(), expected_prefix.c_str(), expected_prefix.length())".as_ptr(),
                &0,
                &strncmp(
                    HeapEntry::name(entry),
                    string::__Cr_c_str_const_e0295(expected_prefix),
                    string::__Cr_length_const_f9999(expected_prefix),
                ),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        533,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"4095u".as_ptr(),
                c"strlen(entry->name())".as_ptr(),
                &4095,
                &rt::strlen(HeapEntry::name(entry)),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        534,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        // It should NOT be the raw format string.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTRNE(
                &raw mut gtest_ar,
                c"\"%s / %s\"".as_ptr(),
                c"entry->name()".as_ptr(),
                c"%s / %s".as_ptr(),
                HeapEntry::name(entry),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        536,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
    }
}

pub static HeapSnapshotTest_LongScriptName_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotTest_LongScriptName_Test_test_info_() {
    *HeapSnapshotTest_LongScriptName_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_58c6);
        string::ctor_0(t_1.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LongScriptName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    500,
                );
                t_2.live()
            },
            GetTypeId_HeapSnapshotTest(),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                500,
            ),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                500,
            ),
            unique_ptr_58c6::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<HeapSnapshotTest_LongScriptName_Test>>(TestFactoryImpl::<
                        HeapSnapshotTest_LongScriptName_Test,
                    >::internal_new_d07fa(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTest_LongScriptName_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotTest::dtor(this as *mut HeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_EphemeronHashTableEdges_Test {
    pub base: HeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_EphemeronHashTableEdges_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTest_EphemeronHashTableEdges_Test),
    pub delete: unsafe fn(*mut HeapSnapshotTest_EphemeronHashTableEdges_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotTest_EphemeronHashTableEdges_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotTest_EphemeronHashTableEdges_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotTest_EphemeronHashTableEdges_Test),
    pub Setup: unsafe fn(*mut HeapSnapshotTest_EphemeronHashTableEdges_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotTest_EphemeronHashTableEdges_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTest_EphemeronHashTableEdges_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTest_EphemeronHashTableEdges_Test_vtable {
        destroy: HeapSnapshotTest_EphemeronHashTableEdges_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotTest_EphemeronHashTableEdges_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotTest_EphemeronHashTableEdges_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotTest_EphemeronHashTableEdges_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotTest::ctor(this as *mut HeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotTest_EphemeronHashTableEdges_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let weak_map_val = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"const weak_map = new WeakMap(); weak_map".as_ptr(),
        );
        let key_val = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"const key = {name: 'my_key'}; key".as_ptr(),
        );
        let val_val = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"const val = {name: 'my_val'}; val".as_ptr(),
        );
        let weak_map = internal_Cast_T_SourceLocation_520_d4b93::<Object, JSWeakMap>(
            Utils::OpenHandle_Data_ptr(
                Local::<crate::include::v8_value::Value>::op_deref(&raw const weak_map_val) as *const Data,
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let key = internal_Cast_T_SourceLocation_520_d4b93::<Object, JSObject>(
            Utils::OpenHandle_Data_ptr(
                Local::<crate::include::v8_value::Value>::op_deref(&raw const key_val) as *const Data,
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let val = internal_Cast_T_SourceLocation_520_d4b93::<Object, JSObject>(
            Utils::OpenHandle_Data_ptr(
                Local::<crate::include::v8_value::Value>::op_deref(&raw const val_val) as *const Data,
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"weak_map.set(key, val);".as_ptr(),
        );
        let snapshot = HeapSnapshotTest::TakeHeapSnapshot(this as *mut HeapSnapshotTest);
        let weak_map_entry = GetEntryFor_Tagged_HeapObject(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            snapshot,
            weak_map.internal_op_deref_const_a21ff().base,
        );
        let key_entry = GetEntryFor_Tagged_HeapObject(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            snapshot,
            key.internal_op_deref_const_a21ff().base,
        );
        let val_entry = GetEntryFor_Tagged_HeapObject(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            snapshot,
            val.internal_op_deref_const_a21ff().base,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"weak_map_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const weak_map_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        561,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"key_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const key_entry,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        562,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"val_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const val_entry,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        563,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        // The WeakMap has 3 edges: map + proto + table.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"weak_map_entry->children_count()".as_ptr(),
                &3,
                &HeapEntry::children_count(weak_map_entry),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        566,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"FindFirstEdgeTo(*weak_map_entry, *key_entry)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                FindFirstEdgeTo(weak_map_entry, key_entry),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        567,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"FindFirstEdgeTo(*weak_map_entry, *val_entry)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                FindFirstEdgeTo(weak_map_entry, val_entry),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        568,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        let table = internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
            JSWeakCollection::table(weak_map.internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection),
            SourceLocation::CurrentIfDebug(),
        );
        let table_entry = GetEntryFor_Tagged_HeapObject(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            snapshot,
            table.base,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"table_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const table_entry,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        573,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
                return;
            }
        }
        // There should be exactly 2 edges: 1) the map and 2) the ephemeron edge from
        // table -> value.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"table_entry->children_count()".as_ptr(),
                &2,
                &HeapEntry::children_count(table_entry),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        577,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        // Verify that there are NO edges from table to key.
        let table_to_key_edge = FindFirstEdgeTo(table_entry, key_entry);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"table_to_key_edge".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                table_to_key_edge,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        582,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        let mut expected_name = rt::room!(string);
        {
            rt::temp!(t_37, string);
            rt::temp!(t_36, string);
            rt::temp!(t_35, string);
            rt::temp!(t_38, string);
            rt::temp!(t_34, string);
            rt::temp!(t_33, string);
            rt::temp!(t_39, string);
            rt::temp!(t_32, string);
            rt::temp!(t_31, string);
            rt::temp!(t_40, string);
            rt::temp!(t_30, string);
            rt::temp!(t_29, string);
            rt::temp!(t_41, string);
            rt::temp!(t_28, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_28.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_29.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                t_30.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_31.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                                t_32.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                        t_33.p(),
                                                        {
                                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(t_34.p(), {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_35.p(), {
                                            op_add_i8_char_traits_i8_allocator_i8_3740(t_36.p(), c" / part of key (".as_ptr(), {
                                                string::ctor_0(t_37.p(), HeapEntry::name(key_entry), rt::zeroed!(allocator<i8>));
                                                t_37.live()
                                            });
                                            t_36.live()
                                        }, c" @".as_ptr());
                                        t_35.live()
                                    }, {
                                        to_string_u32(t_38.p(), HeapEntry::id(key_entry));
                                        t_38.live()
                                    });
                                                            t_34.live()
                                                        },
                                                        c") -> value (".as_ptr(),
                                                    );
                                                    t_33.live()
                                                },
                                                {
                                                    string::ctor_0(
                                                        t_39.p(),
                                                        HeapEntry::name(val_entry),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_39.live()
                                                },
                                            );
                                            t_32.live()
                                        },
                                        c" @".as_ptr(),
                                    );
                                    t_31.live()
                                },
                                {
                                    to_string_u32(t_40.p(), HeapEntry::id(val_entry));
                                    t_40.live()
                                },
                            );
                            t_30.live()
                        },
                        c") pair in WeakMap (table @".as_ptr(),
                    );
                    t_29.live()
                },
                {
                    to_string_u32(t_41.p(), HeapEntry::id(table_entry));
                    t_41.live()
                },
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut expected_name,
                t_28.live(),
                c")".as_ptr(),
            );
        }
        let _expected_name = rt::guard(&raw mut expected_name);
        // Verify that the only edge from table to val is the ephemeron edge.
        let table_to_val_edge = FindFirstEdgeTo(table_entry, val_entry);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"table_to_val_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const table_to_val_edge,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_42, Message);
                    rt::temp!(t_44, AssertHelper);
                    Message::ctor(t_42.p());
                    let a_43 = t_42.live() as *const Message;
                    AssertHelper::ctor(
                        t_44.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        593,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_44.live(), a_43);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kInternal".as_ptr(),
                c"table_to_val_edge->type()".as_ptr(),
                &HeapGraphEdge::kInternal,
                &HeapGraphEdge::type_(table_to_val_edge),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        594,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(HeapGraphEdge::name(
                        table_to_val_edge,
                    ))
                    .ends_with_string_view(string::to_string_view(&raw const expected_name)),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_48, Message);
                    rt::temp!(t_51, string);
                    rt::temp!(t_50, AssertHelper);
                    Message::ctor(t_48.p());
                    let a_49 = t_48.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_50.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        596,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_51.p(),
                                &raw const gtest_are_.assertion_result,
                                c"std::string_view(table_to_val_edge->name()).ends_with(expected_name)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_51.live()
                        }),
                    );
                    AssertHelper::op_assign(t_50.live(), a_49);
                }
            }
        }
        // Verify that the edge from key to val is the ephemeron edge.
        let key_to_val_edge = FindFirstEdgeTo(key_entry, val_entry);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"key_to_val_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const key_to_val_edge,
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        601,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kInternal".as_ptr(),
                c"key_to_val_edge->type()".as_ptr(),
                &HeapGraphEdge::kInternal,
                &HeapGraphEdge::type_(key_to_val_edge),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        602,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(HeapGraphEdge::name(
                        key_to_val_edge,
                    ))
                    .ends_with_string_view(string::to_string_view(&raw const expected_name)),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_61, string);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        604,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_61.p(),
                                &raw const gtest_are_.assertion_result,
                                c"std::string_view(key_to_val_edge->name()).ends_with(expected_name)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_61.live()
                        }),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
    }
}

pub static HeapSnapshotTest_EphemeronHashTableEdges_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotTest_EphemeronHashTableEdges_Test_test_info_() {
    *HeapSnapshotTest_EphemeronHashTableEdges_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2d8f);
        string::ctor_0(t_1.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EphemeronHashTableEdges".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    539,
                );
                t_2.live()
            },
            GetTypeId_HeapSnapshotTest(),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                539,
            ),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                539,
            ),
            unique_ptr_2d8f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotTest_EphemeronHashTableEdges_Test>>(
                    TestFactoryImpl::<HeapSnapshotTest_EphemeronHashTableEdges_Test>::internal_new_d39bb(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTest_EphemeronHashTableEdges_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotTest::dtor(this as *mut HeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotSharedHeapTest_ClientIsolateSnapshot_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotSharedHeapTest_ClientIsolateSnapshot_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotSharedHeapTest_ClientIsolateSnapshot_Test),
    pub delete: unsafe fn(*mut HeapSnapshotSharedHeapTest_ClientIsolateSnapshot_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotSharedHeapTest_ClientIsolateSnapshot_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotSharedHeapTest_ClientIsolateSnapshot_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotSharedHeapTest_ClientIsolateSnapshot_Test),
    pub Setup: unsafe fn(
        *mut HeapSnapshotSharedHeapTest_ClientIsolateSnapshot_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotSharedHeapTest_ClientIsolateSnapshot_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotSharedHeapTest_ClientIsolateSnapshot_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotSharedHeapTest_ClientIsolateSnapshot_Test_vtable {
        destroy: HeapSnapshotSharedHeapTest_ClientIsolateSnapshot_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotSharedHeapTest_ClientIsolateSnapshot_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotSharedHeapTest_ClientIsolateSnapshot_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotSharedHeapTest_ClientIsolateSnapshot_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_ctor_10ddf(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotSharedHeapTest_ClientIsolateSnapshot_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(isolate_wrapper, IsolateWrapper);
        IsolateWrapper::ctor(isolate_wrapper, kNoCounters, false);
        let _isolate_wrapper = rt::guard(isolate_wrapper);
        let client_isolate = IsolateWrapper::isolate(isolate_wrapper);
        let i_client_isolate = client_isolate as *mut Isolate;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Isolate::is_shared_space_isolate(i_client_isolate)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        614,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_client_isolate->is_shared_space_isolate()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let _isolate_scope = rt::scoped(Isolate_Scope::new(client_isolate));
        let _handle_scope = rt::scoped(HandleScope::new(i_client_isolate));
        let context = Context::New(
            client_isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<crate::include::v8_value::Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(i_client_isolate) as *mut FactoryBase<Factory>,
            10,
            allocation_type::kSharedOld,
            AllocationHint::new(),
        );
        let heap_profiler = Heap::heap_profiler(Isolate::heap(i_client_isolate));
        let options = HeapProfiler_HeapSnapshotOptions::new();
        let snapshot = HeapProfiler::TakeSnapshot(heap_profiler, options);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79::<HeapSnapshot>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"snapshot".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const snapshot,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        627,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_usize_u32(
                &raw mut gtest_ar,
                c"snapshot->entries().size()".as_ptr(),
                c"0u".as_ptr(),
                &__Cr_deque_04573::<HeapEntry>::size(HeapSnapshot::entries(snapshot)),
                &0,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        628,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static HeapSnapshotSharedHeapTest_ClientIsolateSnapshot_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotSharedHeapTest_ClientIsolateSnapshot_Test_test_info_() {
    *HeapSnapshotSharedHeapTest_ClientIsolateSnapshot_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f7da);
        string::ctor_0(t_1.p(), c"HeapSnapshotSharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ClientIsolateSnapshot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    610,
                );
                t_2.live()
            },
            GetTypeId_TestJSSharedMemoryWithIsolate(),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                610,
            ),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                610,
            ),
            unique_ptr_f7da::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotSharedHeapTest_ClientIsolateSnapshot_Test>>(
                    TestFactoryImpl::<HeapSnapshotSharedHeapTest_ClientIsolateSnapshot_Test>::internal_new_8b6fe(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotSharedHeapTest_ClientIsolateSnapshot_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_dtor_526f5(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotSharedHeapTest_MainIsolateSnapshot_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotSharedHeapTest_MainIsolateSnapshot_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotSharedHeapTest_MainIsolateSnapshot_Test),
    pub delete: unsafe fn(*mut HeapSnapshotSharedHeapTest_MainIsolateSnapshot_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotSharedHeapTest_MainIsolateSnapshot_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotSharedHeapTest_MainIsolateSnapshot_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotSharedHeapTest_MainIsolateSnapshot_Test),
    pub Setup:
        unsafe fn(*mut HeapSnapshotSharedHeapTest_MainIsolateSnapshot_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotSharedHeapTest_MainIsolateSnapshot_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotSharedHeapTest_MainIsolateSnapshot_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotSharedHeapTest_MainIsolateSnapshot_Test_vtable {
        destroy: HeapSnapshotSharedHeapTest_MainIsolateSnapshot_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotSharedHeapTest_MainIsolateSnapshot_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotSharedHeapTest_MainIsolateSnapshot_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotSharedHeapTest_MainIsolateSnapshot_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_ctor_10ddf(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotSharedHeapTest_MainIsolateSnapshot_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Isolate::is_shared_space_isolate(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        632,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_isolate()->is_shared_space_isolate()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
            WithIsolateMixin_TestJSSharedMemoryWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
        )));
        let context = Context::New(
            WithIsolateMixin_TestJSSharedMemoryWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_TestJSSharedMemoryWithPlatform,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<crate::include::v8_value::Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
            )) as *mut FactoryBase<Factory>,
            10,
            allocation_type::kSharedOld,
            AllocationHint::new(),
        );
        let heap_profiler = Heap::heap_profiler(Isolate::heap(WithIsolateScopeMixin::<
            WithIsolateMixin_TestJSSharedMemoryWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
        )));
        let options = HeapProfiler_HeapSnapshotOptions::new();
        let snapshot = HeapProfiler::TakeSnapshot(heap_profiler, options);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79::<HeapSnapshot>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"snapshot".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const snapshot,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        644,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_usize_u32(
                &raw mut gtest_ar,
                c"snapshot->entries().size()".as_ptr(),
                c"0u".as_ptr(),
                &__Cr_deque_04573::<HeapEntry>::size(HeapSnapshot::entries(snapshot)),
                &0,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        645,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static HeapSnapshotSharedHeapTest_MainIsolateSnapshot_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotSharedHeapTest_MainIsolateSnapshot_Test_test_info_() {
    *HeapSnapshotSharedHeapTest_MainIsolateSnapshot_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e1bb_de1bb);
        string::ctor_0(t_1.p(), c"HeapSnapshotSharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MainIsolateSnapshot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    631,
                );
                t_2.live()
            },
            GetTypeId_TestJSSharedMemoryWithIsolate(),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                631,
            ),
            SuiteApiResolver_TestJSSharedMemoryWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                631,
            ),
            __Cr_unique_ptr_e1bb_de1bb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotSharedHeapTest_MainIsolateSnapshot_Test>>(
                    TestFactoryImpl::<HeapSnapshotSharedHeapTest_MainIsolateSnapshot_Test>::internal_new_cd092(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotSharedHeapTest_MainIsolateSnapshot_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_dtor_526f5(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_ScriptMetadata_Test {
    pub base: HeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_ScriptMetadata_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTest_ScriptMetadata_Test),
    pub delete: unsafe fn(*mut HeapSnapshotTest_ScriptMetadata_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotTest_ScriptMetadata_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotTest_ScriptMetadata_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotTest_ScriptMetadata_Test),
    pub Setup: unsafe fn(*mut HeapSnapshotTest_ScriptMetadata_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotTest_ScriptMetadata_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTest_ScriptMetadata_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTest_ScriptMetadata_Test_vtable {
        destroy: HeapSnapshotTest_ScriptMetadata_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotTest_ScriptMetadata_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotTest_ScriptMetadata_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotTest_ScriptMetadata_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotTest::ctor(this as *mut HeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotTest_ScriptMetadata_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _handle_scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
        ));
        // Compile a script.
        let source = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"var a = 1;".as_ptr(),
        );
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<crate::include::v8_value::Value>::new_T_373::<crate::include::v8_primitive::String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"test-script.js".as_ptr(),
                ),
            ),
            0,
            0,
            false,
            -1,
            Local::<crate::include::v8_value::Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            source,
            origin,
        ));
        MaybeLocal::<crate::include::v8_value::Value>::ToLocalChecked(&mut Script::Run(
            Local::<Script>::op_arrow(&raw const script),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        ));
        // Get internal Script object.
        let fun = internal_Cast_T_SourceLocation_520_cef79::<JSFunction, JSFunction>(
            Utils::v8_OpenDirectHandle_Script_ptr_bool_c5fad(Local::<Script>::op_deref(&raw const script), false),
            SourceLocation::CurrentIfDebug(),
        );
        let i_script = DirectHandle::<crate::src::objects::script::Script>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<crate::src::objects::script::Script>(
                SharedFunctionInfo::script(
                    JSFunction::shared(fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let bool_edges: [*const i8; 8] = [
            c"is_repl_mode".as_ptr(),
            c"break_on_entry".as_ptr(),
            c"produce_compile_hints".as_ptr(),
            c"deserialized".as_ptr(),
            c"origin_is_shared_cross_origin".as_ptr(),
            c"origin_is_opaque".as_ptr(),
            c"origin_is_wasm".as_ptr(),
            c"origin_is_module".as_ptr(),
        ];
        // 1. Verify default values (mostly false, state is compiled).
        let snapshot = HeapSnapshotTest::TakeHeapSnapshot(this as *mut HeapSnapshotTest);
        let script_entry = GetEntryFor_Tagged_HeapObject(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            snapshot,
            i_script.internal_op_deref_const_6bcd5().base,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"script_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const script_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        684,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        // Default state should be compiled.
        let mut compilation_state = GetIntEdge(script_entry, c"compilation_state".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    compilation_state.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, string);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        689,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"compilation_state.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"static_cast<int>(Script::CompilationState::kCompiled)".as_ptr(),
                c"compilation_state.value()".as_ptr(),
                &script_compilation_state::kCompiled,
                __Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut compilation_state),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        691,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        let state_name_edge = GetNamedEdge(script_entry, c"compilation_state_name".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"state_name_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const state_name_edge,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        695,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_14, string);
                EqHelper::Compare_string_const_i8_ptr(
                    &raw mut gtest_ar,
                    c"std::string(\"compiled\")".as_ptr(),
                    c"state_name_edge->to()->name()".as_ptr(),
                    {
                        string::ctor_0(t_14.p(), c"compiled".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_14.live()
                    },
                    &HeapEntry::name(HeapGraphEdge::to(state_name_edge)),
                );
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        696,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        // Defaults should be false.
        for edge_name in rt::values_in(&raw const bool_edges) {
            let mut val = GetBoolEdge(script_entry, edge_name);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        val.base.base.base.base.base.__Cr_has_value_const_bef97(),
                    ),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_18, Message);
                        rt::temp!(t_21, string);
                        rt::temp!(t_20, AssertHelper);
                        Message::ctor(t_18.p());
                        let a_19 = Message::op_shl_const_i8(
                            Message::op_shl_i8_array_ref::<17>(
                                t_18.live(),
                                c"Edge not found: ".as_ptr() as *const [i8; 17],
                            ),
                            edge_name,
                        ) as *const Message;
                        AssertHelper::ctor_string_view(
                            t_20.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            701,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_21.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"val.has_value()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_21.live()
                            }),
                        );
                        AssertHelper::op_assign(t_20.live(), a_19);
                    }
                    return;
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(*__Cr_optional_15d95::<bool>::__Cr_value_f7c19(
                        &raw mut val,
                    )),
                    expected_result: false,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_22, Message);
                        rt::temp!(t_25, string);
                        rt::temp!(t_24, AssertHelper);
                        Message::ctor(t_22.p());
                        let a_23 = Message::op_shl_const_i8(
                            Message::op_shl_i8_array_ref::<26>(
                                t_22.live(),
                                c"Edge is true by default: ".as_ptr() as *const [i8; 26],
                            ),
                            edge_name,
                        ) as *const Message;
                        AssertHelper::ctor_string_view(
                            t_24.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            702,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_25.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"val.value()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_25.live()
                            }),
                        );
                        AssertHelper::op_assign(t_24.live(), a_23);
                    }
                }
            }
        }
        // Set metadata flags.
        crate::src::objects::script::Script::set_compilation_state(
            i_script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            script_compilation_state::kInitial,
        );
        crate::src::objects::script::Script::set_is_repl_mode(
            i_script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            true,
        );
        crate::src::objects::script::Script::set_break_on_entry(
            i_script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            true,
        );
        crate::src::objects::script::Script::set_produce_compile_hints(
            i_script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            true,
        );
        crate::src::objects::script::Script::set_deserialized(
            i_script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            true,
        );
        crate::src::objects::script::Script::set_origin_options(
            i_script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ScriptOriginOptions::new_bool(true, true, true, true),
        );
        // 2. Verify modified values (true, state is initial).
        let snapshot = HeapSnapshotTest::TakeHeapSnapshot(this as *mut HeapSnapshotTest);
        let script_entry = GetEntryFor_Tagged_HeapObject(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            snapshot,
            i_script.internal_op_deref_const_6bcd5().base,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"script_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const script_entry,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        721,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
                return;
            }
        }
        // Verify compilation_state is "initial"
        let mut compilation_state = GetIntEdge(script_entry, c"compilation_state".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    compilation_state.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        726,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"compilation_state.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"static_cast<int>(Script::CompilationState::kInitial)".as_ptr(),
                c"compilation_state.value()".as_ptr(),
                &script_compilation_state::kInitial,
                __Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut compilation_state),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        728,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        let state_name_edge = GetNamedEdge(script_entry, c"compilation_state_name".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"state_name_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const state_name_edge,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor(
                        t_38.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        732,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_39, string);
                EqHelper::Compare_string_const_i8_ptr(
                    &raw mut gtest_ar,
                    c"std::string(\"initial\")".as_ptr(),
                    c"state_name_edge->to()->name()".as_ptr(),
                    {
                        string::ctor_0(t_39.p(), c"initial".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_39.live()
                    },
                    &HeapEntry::name(HeapGraphEdge::to(state_name_edge)),
                );
            }
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        733,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        // Verify booleans are true.
        for edge_name in rt::values_in(&raw const bool_edges) {
            let mut val = GetBoolEdge(script_entry, edge_name);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        val.base.base.base.base.base.__Cr_has_value_const_bef97(),
                    ),
                    expected_result: true,
                };
                let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_43, Message);
                        rt::temp!(t_46, string);
                        rt::temp!(t_45, AssertHelper);
                        Message::ctor(t_43.p());
                        let a_44 = Message::op_shl_const_i8(
                            Message::op_shl_i8_array_ref::<17>(
                                t_43.live(),
                                c"Edge not found: ".as_ptr() as *const [i8; 17],
                            ),
                            edge_name,
                        ) as *const Message;
                        AssertHelper::ctor_string_view(
                            t_45.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            738,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_46.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"val.has_value()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_46.live()
                            }),
                        );
                        AssertHelper::op_assign(t_45.live(), a_44);
                    }
                    return;
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(*__Cr_optional_15d95::<bool>::__Cr_value_f7c19(
                        &raw mut val,
                    )),
                    expected_result: true,
                };
                let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_47, Message);
                        rt::temp!(t_50, string);
                        rt::temp!(t_49, AssertHelper);
                        Message::ctor(t_47.p());
                        let a_48 = Message::op_shl_const_i8(
                            Message::op_shl_i8_array_ref::<16>(
                                t_47.live(),
                                c"Edge is false: ".as_ptr() as *const [i8; 16],
                            ),
                            edge_name,
                        ) as *const Message;
                        AssertHelper::ctor_string_view(
                            t_49.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            739,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_50.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"val.value()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_50.live()
                            }),
                        );
                        AssertHelper::op_assign(t_49.live(), a_48);
                    }
                }
            }
        }
    }
}

pub static HeapSnapshotTest_ScriptMetadata_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotTest_ScriptMetadata_Test_test_info_() {
    *HeapSnapshotTest_ScriptMetadata_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d0e6);
        string::ctor_0(t_1.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ScriptMetadata".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    650,
                );
                t_2.live()
            },
            GetTypeId_HeapSnapshotTest(),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                650,
            ),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                650,
            ),
            unique_ptr_d0e6::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<HeapSnapshotTest_ScriptMetadata_Test>>(TestFactoryImpl::<
                        HeapSnapshotTest_ScriptMetadata_Test,
                    >::internal_new_9aee8(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTest_ScriptMetadata_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotTest::dtor(this as *mut HeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_InstructionStreamReferences_Test {
    pub base: HeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_InstructionStreamReferences_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTest_InstructionStreamReferences_Test),
    pub delete: unsafe fn(*mut HeapSnapshotTest_InstructionStreamReferences_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotTest_InstructionStreamReferences_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotTest_InstructionStreamReferences_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotTest_InstructionStreamReferences_Test),
    pub Setup:
        unsafe fn(*mut HeapSnapshotTest_InstructionStreamReferences_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotTest_InstructionStreamReferences_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTest_InstructionStreamReferences_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTest_InstructionStreamReferences_Test_vtable {
        destroy: HeapSnapshotTest_InstructionStreamReferences_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotTest_InstructionStreamReferences_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotTest_InstructionStreamReferences_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotTest_InstructionStreamReferences_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotTest::ctor(this as *mut HeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotTest_InstructionStreamReferences_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).jitless.to_bool() {
            return;
        }
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"function bar(x) { return x.a + 1; }\nfunction foo(obj) { return bar(obj) + 'constant_string'; }\nlet obj = {a: 1};\n%NeverOptimizeFunction(bar);\n%PrepareFunctionForOptimization(foo);\nbar(obj);\nfoo(obj);\n%OptimizeFunctionOnNextCall(foo);\nfoo(obj);\n".as_ptr());
        let snapshot = HeapSnapshotTest::TakeHeapSnapshot(this as *mut HeapSnapshotTest);
        let foo_entry = GetEntryByName(
            snapshot,
            c"foo".as_ptr(),
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(HeapEntry::kClosure),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"foo_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const foo_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        762,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let code_edge = GetNamedEdge(foo_entry, c"code".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"code_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const code_edge,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        765,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        let code_entry = HeapGraphEdge::to(code_edge) as *const HeapEntry;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"code_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const code_entry,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        767,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        let istream_edge = GetNamedEdge(code_entry, c"instruction_stream".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"istream_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const istream_edge,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        771,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
        let istream_entry = HeapGraphEdge::to(istream_edge) as *const HeapEntry;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"istream_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const istream_entry,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        773,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
        let back_code_edge = GetNamedEdge(istream_entry, c"code".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"back_code_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const back_code_edge,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        776,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_1ea39::<HeapEntry>(
                &raw mut gtest_ar,
                c"code_entry".as_ptr(),
                c"back_code_edge->to()".as_ptr(),
                &raw const code_entry,
                &HeapGraphEdge::to(back_code_edge),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        777,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        let reloc_info_edge = GetNamedEdge(istream_entry, c"relocation_info".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"reloc_info_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const reloc_info_edge,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        781,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kInternal".as_ptr(),
                c"reloc_info_edge->type()".as_ptr(),
                &HeapGraphEdge::kInternal,
                &HeapGraphEdge::type_(reloc_info_edge),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        782,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        // foo has a weak edge to bar's InstructionStream.
        let bar_entry = GetEntryByName(
            snapshot,
            c"bar".as_ptr(),
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(HeapEntry::kClosure),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"bar_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const bar_entry,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        787,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
                return;
            }
        }
        let bar_code_edge = GetNamedEdge(bar_entry, c"code".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"bar_code_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const bar_code_edge,
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        790,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
                return;
            }
        }
        let bar_code_entry = HeapGraphEdge::to(bar_code_edge) as *const HeapEntry;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"bar_code_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const bar_code_entry,
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        792,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
                return;
            }
        }
        let call_edge = FindFirstEdgeTo(istream_entry, bar_entry);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"call_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const call_edge,
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        795,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kWeak".as_ptr(),
                c"call_edge->type()".as_ptr(),
                &HeapGraphEdge::kWeak,
                &HeapGraphEdge::type_(call_edge),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        796,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        // foo should also reference the string "constant_string".
        let string_entry = GetEntryByName(
            snapshot,
            c"constant_string".as_ptr(),
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"string_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const string_entry,
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        800,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
                return;
            }
        }
        let string_edge = FindFirstEdgeTo(istream_entry, string_entry);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"string_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const string_edge,
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        804,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kHidden".as_ptr(),
                c"string_edge->type()".as_ptr(),
                &HeapGraphEdge::kHidden,
                &HeapGraphEdge::type_(string_edge),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        805,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        let mut hidden_edge_count: i32 = 0;
        let mut weak_edge_count: i32 = 0;
        let mut i: i32 = 0;
        while i < HeapEntry::children_count(istream_entry) {
            let edge = HeapEntry::child_const(istream_entry, i);
            // ExtractInstructionStreamReferences emits RelocInfo edges as either weak
            // or hidden. The code and relocation_info fields are emitted as internal
            // edges.
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        HeapGraphEdge::type_(edge) == HeapGraphEdge::kInternal
                            || HeapGraphEdge::type_(edge) == HeapGraphEdge::kHidden
                            || HeapGraphEdge::type_(edge) == HeapGraphEdge::kWeak,
                    ),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_52, Message);
                        rt::temp!(t_55, string);
                        rt::temp!(t_54, AssertHelper);
                        Message::ctor(t_52.p());
                        let a_53 = t_52.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_54.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            816,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(t_55.p(), &raw const gtest_are_.assertion_result, c"edge->type() == HeapGraphEdge::kInternal || edge->type() == HeapGraphEdge::kHidden || edge->type() == HeapGraphEdge::kWeak".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_55.live()
                            }),
                        );
                        AssertHelper::op_assign(t_54.live(), a_53);
                    }
                }
            }
            if HeapGraphEdge::type_(edge) == HeapGraphEdge::kHidden {
                hidden_edge_count = hidden_edge_count.wrapping_add(1);
            } else if HeapGraphEdge::type_(edge) == HeapGraphEdge::kWeak {
                weak_edge_count = weak_edge_count.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_i32_i32(
                &raw mut gtest_ar,
                c"hidden_edge_count".as_ptr(),
                c"0".as_ptr(),
                &raw const hidden_edge_count,
                &0,
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_56, Message);
                    rt::temp!(t_58, AssertHelper);
                    Message::ctor(t_56.p());
                    let a_57 = t_56.live() as *const Message;
                    AssertHelper::ctor(
                        t_58.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        823,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_58.live(), a_57);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_i32_i32(
                &raw mut gtest_ar,
                c"weak_edge_count".as_ptr(),
                c"0".as_ptr(),
                &raw const weak_edge_count,
                &0,
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_59, Message);
                    rt::temp!(t_61, AssertHelper);
                    Message::ctor(t_59.p());
                    let a_60 = t_59.live() as *const Message;
                    AssertHelper::ctor(
                        t_61.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        824,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_61.live(), a_60);
                }
            }
        }
    }
}

pub static HeapSnapshotTest_InstructionStreamReferences_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotTest_InstructionStreamReferences_Test_test_info_() {
    *HeapSnapshotTest_InstructionStreamReferences_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0e81);
        string::ctor_0(t_1.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InstructionStreamReferences".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    744,
                );
                t_2.live()
            },
            GetTypeId_HeapSnapshotTest(),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                744,
            ),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                744,
            ),
            unique_ptr_0e81::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotTest_InstructionStreamReferences_Test>>(
                    TestFactoryImpl::<HeapSnapshotTest_InstructionStreamReferences_Test>::internal_new_103fc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTest_InstructionStreamReferences_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotTest::dtor(this as *mut HeapSnapshotTest); }
}

pub unsafe fn GetClosureContext(snapshot: *mut HeapSnapshot, name: *const i8) -> *const HeapEntry {
    let closure = GetEntryByName(snapshot, name, __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(HeapEntry::kClosure));
    if closure.is_null() {
        return std::ptr::null::<HeapEntry>();
    }
    let context_edge = GetNamedEdge(closure, c"context".as_ptr());
    if context_edge.is_null() {
        return std::ptr::null::<HeapEntry>();
    }
    HeapGraphEdge::to(context_edge)
}

pub unsafe fn AssertContextType(
    context_entry: *const HeapEntry,
    expected_instance_type: InstanceType,
    expected_instance_type_name: *const i8,
    expected_scope_type: ScopeType,
    expected_scope_type_name: *const i8,
) {
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"context_entry".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &raw const context_entry,
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor(
                    t_3.p(),
                    TestPartResult::kFatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                    841,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
            return;
        }
    }
    let map_edge = GetNamedEdge(context_entry, c"map".as_ptr());
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"map_edge".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &raw const map_edge,
        );
        let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_4, Message);
                rt::temp!(t_6, AssertHelper);
                Message::ctor(t_4.p());
                let a_5 = t_4.live() as *const Message;
                AssertHelper::ctor(
                    t_6.p(),
                    TestPartResult::kFatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                    844,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
            return;
        }
    }
    let map_entry = HeapGraphEdge::to(map_edge) as *const HeapEntry;
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_i32_optional_i32(
            &raw mut gtest_ar,
            c"static_cast<int>(expected_instance_type)".as_ptr(),
            c"GetIntEdge(map_entry, \"instance_type\")".as_ptr(),
            &(expected_instance_type as i32),
            &GetIntEdge(map_entry, c"instance_type".as_ptr()),
        );
        let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_7, Message);
                rt::temp!(t_9, AssertHelper);
                Message::ctor(t_7.p());
                let a_8 = t_7.live() as *const Message;
                AssertHelper::ctor(
                    t_9.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                    847,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
        }
    }
    let instance_type_name_edge = GetNamedEdge(map_entry, c"instance_type_name".as_ptr());
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"instance_type_name_edge".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &raw const instance_type_name_edge,
        );
        let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_10, Message);
                rt::temp!(t_12, AssertHelper);
                Message::ctor(t_10.p());
                let a_11 = t_10.live() as *const Message;
                AssertHelper::ctor(
                    t_12.p(),
                    TestPartResult::kFatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                    850,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_12.live(), a_11);
            }
            return;
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        CmpHelperSTREQ(
            &raw mut gtest_ar,
            c"expected_instance_type_name".as_ptr(),
            c"instance_type_name_edge->to()->name()".as_ptr(),
            expected_instance_type_name,
            HeapEntry::name(HeapGraphEdge::to(instance_type_name_edge)),
        );
        let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_13, Message);
                rt::temp!(t_15, AssertHelper);
                Message::ctor(t_13.p());
                let a_14 = t_13.live() as *const Message;
                AssertHelper::ctor(
                    t_15.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                    852,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_15.live(), a_14);
            }
        }
    }
    let scope_info_edge = GetNamedEdge(context_entry, c"scope_info".as_ptr());
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"scope_info_edge".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &raw const scope_info_edge,
        );
        let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_16, Message);
                rt::temp!(t_18, AssertHelper);
                Message::ctor(t_16.p());
                let a_17 = t_16.live() as *const Message;
                AssertHelper::ctor(
                    t_18.p(),
                    TestPartResult::kFatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                    856,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_18.live(), a_17);
            }
            return;
        }
    }
    let scope_info_entry = HeapGraphEdge::to(scope_info_edge) as *const HeapEntry;
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_i32_optional_i32(
            &raw mut gtest_ar,
            c"static_cast<int>(expected_scope_type)".as_ptr(),
            c"GetIntEdge(scope_info_entry, \"scope_type\")".as_ptr(),
            &(expected_scope_type as i32),
            &GetIntEdge(scope_info_entry, c"scope_type".as_ptr()),
        );
        let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_19, Message);
                rt::temp!(t_21, AssertHelper);
                Message::ctor(t_19.p());
                let a_20 = t_19.live() as *const Message;
                AssertHelper::ctor(
                    t_21.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                    859,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_21.live(), a_20);
            }
        }
    }
    let scope_type_name_edge = GetNamedEdge(scope_info_entry, c"scope_type_name".as_ptr());
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"scope_type_name_edge".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &raw const scope_type_name_edge,
        );
        let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_22, Message);
                rt::temp!(t_24, AssertHelper);
                Message::ctor(t_22.p());
                let a_23 = t_22.live() as *const Message;
                AssertHelper::ctor(
                    t_24.p(),
                    TestPartResult::kFatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                    862,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_24.live(), a_23);
            }
            return;
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        CmpHelperSTREQ(
            &raw mut gtest_ar,
            c"expected_scope_type_name".as_ptr(),
            c"scope_type_name_edge->to()->name()".as_ptr(),
            expected_scope_type_name,
            HeapEntry::name(HeapGraphEdge::to(scope_type_name_edge)),
        );
        let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_25, Message);
                rt::temp!(t_27, AssertHelper);
                Message::ctor(t_25.p());
                let a_26 = t_25.live() as *const Message;
                AssertHelper::ctor(
                    t_27.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                    863,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_27.live(), a_26);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_FunctionContextVariables_Test {
    pub base: HeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_FunctionContextVariables_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTest_FunctionContextVariables_Test),
    pub delete: unsafe fn(*mut HeapSnapshotTest_FunctionContextVariables_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotTest_FunctionContextVariables_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotTest_FunctionContextVariables_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotTest_FunctionContextVariables_Test),
    pub Setup:
        unsafe fn(*mut HeapSnapshotTest_FunctionContextVariables_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotTest_FunctionContextVariables_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTest_FunctionContextVariables_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTest_FunctionContextVariables_Test_vtable {
        destroy: HeapSnapshotTest_FunctionContextVariables_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotTest_FunctionContextVariables_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotTest_FunctionContextVariables_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotTest_FunctionContextVariables_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotTest::ctor(this as *mut HeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotTest_FunctionContextVariables_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"function factory() {\n  let func_var = { name: 'function_scope_object' };\n  return function closure() { return func_var; };\n}\nglobalThis.f = factory();".as_ptr());
        let snapshot = HeapSnapshotTest::TakeHeapSnapshot(this as *mut HeapSnapshotTest);
        let func_context_entry = GetClosureContext(snapshot, c"closure".as_ptr());
        AssertContextType(
            func_context_entry,
            instance_types::FUNCTION_CONTEXT_TYPE,
            c"FUNCTION_CONTEXT_TYPE".as_ptr(),
            FUNCTION_SCOPE,
            c"FUNCTION_SCOPE".as_ptr(),
        );
        let func_var_edge = GetNamedEdge(func_context_entry, c"func_var".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"func_var_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const func_var_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        881,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kContextVariable".as_ptr(),
                c"func_var_edge->type()".as_ptr(),
                &HeapGraphEdge::kContextVariable,
                &HeapGraphEdge::type_(func_var_edge),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        882,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static HeapSnapshotTest_FunctionContextVariables_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotTest_FunctionContextVariables_Test_test_info_() {
    *HeapSnapshotTest_FunctionContextVariables_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f4e9_3f4e9);
        string::ctor_0(t_1.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FunctionContextVariables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    866,
                );
                t_2.live()
            },
            GetTypeId_HeapSnapshotTest(),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                866,
            ),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                866,
            ),
            __Cr_unique_ptr_f4e9_3f4e9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotTest_FunctionContextVariables_Test>>(
                    TestFactoryImpl::<HeapSnapshotTest_FunctionContextVariables_Test>::internal_new_d697b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTest_FunctionContextVariables_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotTest::dtor(this as *mut HeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_BlockContextVariables_Test {
    pub base: HeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_BlockContextVariables_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTest_BlockContextVariables_Test),
    pub delete: unsafe fn(*mut HeapSnapshotTest_BlockContextVariables_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotTest_BlockContextVariables_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotTest_BlockContextVariables_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotTest_BlockContextVariables_Test),
    pub Setup: unsafe fn(*mut HeapSnapshotTest_BlockContextVariables_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotTest_BlockContextVariables_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTest_BlockContextVariables_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTest_BlockContextVariables_Test_vtable {
        destroy: HeapSnapshotTest_BlockContextVariables_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotTest_BlockContextVariables_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotTest_BlockContextVariables_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotTest_BlockContextVariables_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotTest::ctor(this as *mut HeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotTest_BlockContextVariables_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"function factory() {\n  {\n    let block_var = { name: 'block_scope_object' };\n    return function closure() { return block_var; };\n  }\n}\nglobalThis.f = factory();".as_ptr());
        let snapshot = HeapSnapshotTest::TakeHeapSnapshot(this as *mut HeapSnapshotTest);
        let block_context_entry = GetClosureContext(snapshot, c"closure".as_ptr());
        AssertContextType(
            block_context_entry,
            instance_types::BLOCK_CONTEXT_TYPE,
            c"BLOCK_CONTEXT_TYPE".as_ptr(),
            BLOCK_SCOPE,
            c"BLOCK_SCOPE".as_ptr(),
        );
        let block_var_edge = GetNamedEdge(block_context_entry, c"block_var".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"block_var_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const block_var_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        902,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kContextVariable".as_ptr(),
                c"block_var_edge->type()".as_ptr(),
                &HeapGraphEdge::kContextVariable,
                &HeapGraphEdge::type_(block_var_edge),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        903,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static HeapSnapshotTest_BlockContextVariables_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotTest_BlockContextVariables_Test_test_info_() {
    *HeapSnapshotTest_BlockContextVariables_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_398a);
        string::ctor_0(t_1.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BlockContextVariables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    885,
                );
                t_2.live()
            },
            GetTypeId_HeapSnapshotTest(),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                885,
            ),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                885,
            ),
            unique_ptr_398a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotTest_BlockContextVariables_Test>>(
                    TestFactoryImpl::<HeapSnapshotTest_BlockContextVariables_Test>::internal_new_ff558(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTest_BlockContextVariables_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotTest::dtor(this as *mut HeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_CatchContextVariables_Test {
    pub base: HeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_CatchContextVariables_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTest_CatchContextVariables_Test),
    pub delete: unsafe fn(*mut HeapSnapshotTest_CatchContextVariables_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotTest_CatchContextVariables_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotTest_CatchContextVariables_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotTest_CatchContextVariables_Test),
    pub Setup: unsafe fn(*mut HeapSnapshotTest_CatchContextVariables_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotTest_CatchContextVariables_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTest_CatchContextVariables_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTest_CatchContextVariables_Test_vtable {
        destroy: HeapSnapshotTest_CatchContextVariables_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotTest_CatchContextVariables_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotTest_CatchContextVariables_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotTest_CatchContextVariables_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotTest::ctor(this as *mut HeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotTest_CatchContextVariables_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"function factory() {\n  try {\n    throw { name: 'catch_scope_object' };\n  } catch (catch_var) {\n    return function closure() { return catch_var; };\n  }\n}\nglobalThis.f = factory();".as_ptr());
        let snapshot = HeapSnapshotTest::TakeHeapSnapshot(this as *mut HeapSnapshotTest);
        let catch_context_entry = GetClosureContext(snapshot, c"closure".as_ptr());
        AssertContextType(
            catch_context_entry,
            instance_types::CATCH_CONTEXT_TYPE,
            c"CATCH_CONTEXT_TYPE".as_ptr(),
            CATCH_SCOPE,
            c"CATCH_SCOPE".as_ptr(),
        );
        let catch_var_edge = GetNamedEdge(catch_context_entry, c"catch_var".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"catch_var_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const catch_var_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        924,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kContextVariable".as_ptr(),
                c"catch_var_edge->type()".as_ptr(),
                &HeapGraphEdge::kContextVariable,
                &HeapGraphEdge::type_(catch_var_edge),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        925,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static HeapSnapshotTest_CatchContextVariables_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotTest_CatchContextVariables_Test_test_info_() {
    *HeapSnapshotTest_CatchContextVariables_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ce0a);
        string::ctor_0(t_1.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CatchContextVariables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    906,
                );
                t_2.live()
            },
            GetTypeId_HeapSnapshotTest(),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                906,
            ),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                906,
            ),
            unique_ptr_ce0a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotTest_CatchContextVariables_Test>>(
                    TestFactoryImpl::<HeapSnapshotTest_CatchContextVariables_Test>::internal_new_67c9a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTest_CatchContextVariables_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotTest::dtor(this as *mut HeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_SloppyEvalContextVariables_Test {
    pub base: HeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_SloppyEvalContextVariables_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTest_SloppyEvalContextVariables_Test),
    pub delete: unsafe fn(*mut HeapSnapshotTest_SloppyEvalContextVariables_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotTest_SloppyEvalContextVariables_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotTest_SloppyEvalContextVariables_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotTest_SloppyEvalContextVariables_Test),
    pub Setup:
        unsafe fn(*mut HeapSnapshotTest_SloppyEvalContextVariables_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotTest_SloppyEvalContextVariables_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTest_SloppyEvalContextVariables_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTest_SloppyEvalContextVariables_Test_vtable {
        destroy: HeapSnapshotTest_SloppyEvalContextVariables_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotTest_SloppyEvalContextVariables_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotTest_SloppyEvalContextVariables_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotTest_SloppyEvalContextVariables_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotTest::ctor(this as *mut HeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotTest_SloppyEvalContextVariables_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"function factory() {\n  return eval('let eval_var = { name: \"eval_scope_object\" }; function closure() { return eval_var; }; closure;');\n}\nglobalThis.f = factory();".as_ptr());
        let snapshot = HeapSnapshotTest::TakeHeapSnapshot(this as *mut HeapSnapshotTest);
        let eval_context_entry = GetClosureContext(snapshot, c"closure".as_ptr());
        AssertContextType(
            eval_context_entry,
            instance_types::EVAL_CONTEXT_TYPE,
            c"EVAL_CONTEXT_TYPE".as_ptr(),
            EVAL_SCOPE,
            c"EVAL_SCOPE".as_ptr(),
        );
        let eval_var_edge = GetNamedEdge(eval_context_entry, c"eval_var".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"eval_var_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const eval_var_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        943,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kContextVariable".as_ptr(),
                c"eval_var_edge->type()".as_ptr(),
                &HeapGraphEdge::kContextVariable,
                &HeapGraphEdge::type_(eval_var_edge),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        944,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static HeapSnapshotTest_SloppyEvalContextVariables_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotTest_SloppyEvalContextVariables_Test_test_info_() {
    *HeapSnapshotTest_SloppyEvalContextVariables_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ba9f_5ba9f);
        string::ctor_0(t_1.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SloppyEvalContextVariables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    928,
                );
                t_2.live()
            },
            GetTypeId_HeapSnapshotTest(),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                928,
            ),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                928,
            ),
            __Cr_unique_ptr_ba9f_5ba9f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotTest_SloppyEvalContextVariables_Test>>(
                    TestFactoryImpl::<HeapSnapshotTest_SloppyEvalContextVariables_Test>::internal_new_812e1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTest_SloppyEvalContextVariables_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotTest::dtor(this as *mut HeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_ForOfLoopBlockContextVariables_Test {
    pub base: HeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_ForOfLoopBlockContextVariables_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTest_ForOfLoopBlockContextVariables_Test),
    pub delete: unsafe fn(*mut HeapSnapshotTest_ForOfLoopBlockContextVariables_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotTest_ForOfLoopBlockContextVariables_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotTest_ForOfLoopBlockContextVariables_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotTest_ForOfLoopBlockContextVariables_Test),
    pub Setup:
        unsafe fn(*mut HeapSnapshotTest_ForOfLoopBlockContextVariables_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotTest_ForOfLoopBlockContextVariables_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTest_ForOfLoopBlockContextVariables_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTest_ForOfLoopBlockContextVariables_Test_vtable {
        destroy: HeapSnapshotTest_ForOfLoopBlockContextVariables_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotTest_ForOfLoopBlockContextVariables_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotTest_ForOfLoopBlockContextVariables_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotTest_ForOfLoopBlockContextVariables_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotTest::ctor(this as *mut HeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotTest_ForOfLoopBlockContextVariables_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"function factory() {\n  const closures = [];\n  for (let item of [{ name: 'item_1' }, { name: 'item_2' }]) {\n    closures.push(function closure() { return item; });\n  }\n  return closures;\n}\nglobalThis.closures = factory();".as_ptr());
        let snapshot = HeapSnapshotTest::TakeHeapSnapshot(this as *mut HeapSnapshotTest);
        let block_context_entry = GetClosureContext(snapshot, c"closure".as_ptr());
        AssertContextType(
            block_context_entry,
            instance_types::BLOCK_CONTEXT_TYPE,
            c"BLOCK_CONTEXT_TYPE".as_ptr(),
            BLOCK_SCOPE,
            c"BLOCK_SCOPE".as_ptr(),
        );
        let item_var_edge = GetNamedEdge(block_context_entry, c"item".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"item_var_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const item_var_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        965,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kContextVariable".as_ptr(),
                c"item_var_edge->type()".as_ptr(),
                &HeapGraphEdge::kContextVariable,
                &HeapGraphEdge::type_(item_var_edge),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        966,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static HeapSnapshotTest_ForOfLoopBlockContextVariables_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotTest_ForOfLoopBlockContextVariables_Test_test_info_() {
    *HeapSnapshotTest_ForOfLoopBlockContextVariables_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d7d0);
        string::ctor_0(t_1.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ForOfLoopBlockContextVariables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    947,
                );
                t_2.live()
            },
            GetTypeId_HeapSnapshotTest(),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                947,
            ),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                947,
            ),
            unique_ptr_d7d0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotTest_ForOfLoopBlockContextVariables_Test>>(
                    TestFactoryImpl::<HeapSnapshotTest_ForOfLoopBlockContextVariables_Test>::internal_new_a5439(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTest_ForOfLoopBlockContextVariables_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotTest::dtor(this as *mut HeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_NativeContextGlobalVariable_Test {
    pub base: HeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_NativeContextGlobalVariable_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTest_NativeContextGlobalVariable_Test),
    pub delete: unsafe fn(*mut HeapSnapshotTest_NativeContextGlobalVariable_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotTest_NativeContextGlobalVariable_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotTest_NativeContextGlobalVariable_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotTest_NativeContextGlobalVariable_Test),
    pub Setup:
        unsafe fn(*mut HeapSnapshotTest_NativeContextGlobalVariable_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotTest_NativeContextGlobalVariable_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTest_NativeContextGlobalVariable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTest_NativeContextGlobalVariable_Test_vtable {
        destroy: HeapSnapshotTest_NativeContextGlobalVariable_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotTest_NativeContextGlobalVariable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotTest_NativeContextGlobalVariable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotTest_NativeContextGlobalVariable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotTest::ctor(this as *mut HeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotTest_NativeContextGlobalVariable_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"var global_var = { name: 'global_var_object' };".as_ptr(),
        );
        let snapshot = HeapSnapshotTest::TakeHeapSnapshot(this as *mut HeapSnapshotTest);
        let native_context_entry = GetEntryByName(
            snapshot,
            c"system / NativeContext".as_ptr(),
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(HeapEntry::kNative),
        );
        AssertContextType(
            native_context_entry,
            instance_types::NATIVE_CONTEXT_TYPE,
            c"NATIVE_CONTEXT_TYPE".as_ptr(),
            SCRIPT_SCOPE,
            c"SCRIPT_SCOPE".as_ptr(),
        );
        let global_obj_edge = GetNamedEdge(native_context_entry, c"global_object".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"global_obj_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const global_obj_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        980,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let global_obj_entry = HeapGraphEdge::to(global_obj_edge) as *const HeapEntry;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"global_obj_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const global_obj_entry,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        982,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        let global_var_edge = GetNamedEdge(global_obj_entry, c"global_var".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"global_var_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const global_var_edge,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        986,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kProperty".as_ptr(),
                c"global_var_edge->type()".as_ptr(),
                &HeapGraphEdge::kProperty,
                &HeapGraphEdge::type_(global_var_edge),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        987,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static HeapSnapshotTest_NativeContextGlobalVariable_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotTest_NativeContextGlobalVariable_Test_test_info_() {
    *HeapSnapshotTest_NativeContextGlobalVariable_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_48e3);
        string::ctor_0(t_1.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NativeContextGlobalVariable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    969,
                );
                t_2.live()
            },
            GetTypeId_HeapSnapshotTest(),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                969,
            ),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                969,
            ),
            unique_ptr_48e3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotTest_NativeContextGlobalVariable_Test>>(
                    TestFactoryImpl::<HeapSnapshotTest_NativeContextGlobalVariable_Test>::internal_new_1286d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTest_NativeContextGlobalVariable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotTest::dtor(this as *mut HeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_ScriptContextVariables_Test {
    pub base: HeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_ScriptContextVariables_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTest_ScriptContextVariables_Test),
    pub delete: unsafe fn(*mut HeapSnapshotTest_ScriptContextVariables_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotTest_ScriptContextVariables_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotTest_ScriptContextVariables_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotTest_ScriptContextVariables_Test),
    pub Setup: unsafe fn(*mut HeapSnapshotTest_ScriptContextVariables_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotTest_ScriptContextVariables_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTest_ScriptContextVariables_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTest_ScriptContextVariables_Test_vtable {
        destroy: HeapSnapshotTest_ScriptContextVariables_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotTest_ScriptContextVariables_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotTest_ScriptContextVariables_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotTest_ScriptContextVariables_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotTest::ctor(this as *mut HeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotTest_ScriptContextVariables_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"let script_let_var = { name: 'script_let_object' };\nconst script_const_var = { name: 'script_const_object' };\nglobalThis.closure = function closure() {\n  return [script_let_var, script_const_var];\n};".as_ptr());
        let snapshot = HeapSnapshotTest::TakeHeapSnapshot(this as *mut HeapSnapshotTest);
        let script_context_entry = GetClosureContext(snapshot, c"closure".as_ptr());
        AssertContextType(
            script_context_entry,
            instance_types::SCRIPT_CONTEXT_TYPE,
            c"SCRIPT_CONTEXT_TYPE".as_ptr(),
            SCRIPT_SCOPE,
            c"SCRIPT_SCOPE".as_ptr(),
        );
        let let_var_edge = GetNamedEdge(script_context_entry, c"script_let_var".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"let_var_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const let_var_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1006,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kContextVariable".as_ptr(),
                c"let_var_edge->type()".as_ptr(),
                &HeapGraphEdge::kContextVariable,
                &HeapGraphEdge::type_(let_var_edge),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1007,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let const_var_edge = GetNamedEdge(script_context_entry, c"script_const_var".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"const_var_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const const_var_edge,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1011,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kContextVariable".as_ptr(),
                c"const_var_edge->type()".as_ptr(),
                &HeapGraphEdge::kContextVariable,
                &HeapGraphEdge::type_(const_var_edge),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1012,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        let previous_edge = GetNamedEdge(script_context_entry, c"previous".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"previous_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const previous_edge,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1016,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
        let native_context_entry = HeapGraphEdge::to(previous_edge) as *const HeapEntry;
        AssertContextType(
            native_context_entry,
            instance_types::NATIVE_CONTEXT_TYPE,
            c"NATIVE_CONTEXT_TYPE".as_ptr(),
            SCRIPT_SCOPE,
            c"SCRIPT_SCOPE".as_ptr(),
        );
    }
}

pub static HeapSnapshotTest_ScriptContextVariables_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotTest_ScriptContextVariables_Test_test_info_() {
    *HeapSnapshotTest_ScriptContextVariables_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b7c0);
        string::ctor_0(t_1.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ScriptContextVariables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    990,
                );
                t_2.live()
            },
            GetTypeId_HeapSnapshotTest(),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                990,
            ),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                990,
            ),
            unique_ptr_b7c0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotTest_ScriptContextVariables_Test>>(
                    TestFactoryImpl::<HeapSnapshotTest_ScriptContextVariables_Test>::internal_new_fd633(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTest_ScriptContextVariables_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotTest::dtor(this as *mut HeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_ScriptSourceStringsUntruncated_Test {
    pub base: HeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_ScriptSourceStringsUntruncated_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTest_ScriptSourceStringsUntruncated_Test),
    pub delete: unsafe fn(*mut HeapSnapshotTest_ScriptSourceStringsUntruncated_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotTest_ScriptSourceStringsUntruncated_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotTest_ScriptSourceStringsUntruncated_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotTest_ScriptSourceStringsUntruncated_Test),
    pub Setup:
        unsafe fn(*mut HeapSnapshotTest_ScriptSourceStringsUntruncated_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotTest_ScriptSourceStringsUntruncated_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTest_ScriptSourceStringsUntruncated_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTest_ScriptSourceStringsUntruncated_Test_vtable {
        destroy: HeapSnapshotTest_ScriptSourceStringsUntruncated_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotTest_ScriptSourceStringsUntruncated_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotTest_ScriptSourceStringsUntruncated_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotTest_ScriptSourceStringsUntruncated_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotTest::ctor(this as *mut HeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotTest_ScriptSourceStringsUntruncated_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut script_source = rt::room!(string);
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_3740(
                t_1.p(),
                c"function very_long_function_name() { /* ".as_ptr(),
                {
                    string::ctor_0_usize_i8_allocator_i8_ref_1051(
                        t_2.p(),
                        1500,
                        b'x' as i8,
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                },
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut script_source,
                t_1.live(),
                c" */ return 42; }".as_ptr(),
            );
        }
        let _script_source = rt::guard(&raw mut script_source);
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            string::__Cr_c_str_const_e0295(&raw const script_source),
        );
        // Also test a dynamically constructed ConsString script source via eval.
        let mut eval_script_source = rt::room!(string);
        {
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            op_add_i8_char_traits_i8_allocator_i8_3740(t_3.p(), c"function cons_script_func() { /* ".as_ptr(), {
                string::ctor_0_usize_i8_allocator_i8_ref_1051(t_4.p(), 1500, b'z' as i8, rt::zeroed!(allocator<i8>));
                t_4.live()
            });
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut eval_script_source,
                t_3.live(),
                c" */ }".as_ptr(),
            );
        }
        let _eval_script_source = rt::guard(&raw mut eval_script_source);
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"eval('function cons_script_func() { /* ' + 'z'.repeat(1500) + ' */ }');".as_ptr(),
        );
        rt::local!(regular_content, string);
        string::ctor_0_usize_i8_allocator_i8_ref_1051(regular_content, 1500, b'y' as i8, rt::zeroed!(allocator<i8>));
        let _regular_content = rt::guard(regular_content);
        {
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_5.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8(
                        t_6.p(),
                        c"globalThis.regular_long_string = '".as_ptr(),
                        regular_content,
                    );
                    t_6.live()
                },
                c"';".as_ptr(),
            );
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                string::__Cr_c_str_const_e0295(t_5.live()),
            );
        }
        let snapshot = HeapSnapshotTest::TakeHeapSnapshot(this as *mut HeapSnapshotTest);
        let script_source_entry = GetEntryByName(
            snapshot,
            string::__Cr_c_str_const_e0295(&raw const script_source),
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(HeapEntry::kString),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"script_source_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const script_source_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1042,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTREQ(
                &raw mut gtest_ar,
                c"script_source.c_str()".as_ptr(),
                c"script_source_entry->name()".as_ptr(),
                string::__Cr_c_str_const_e0295(&raw const script_source),
                HeapEntry::name(script_source_entry),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1043,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        // Truncated flag should not be present on script source entry.
        let script_truncated = GetBoolEdge(script_source_entry, c"truncated".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    script_truncated.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        1048,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"script_truncated.has_value()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        // ConsString script source should also not be truncated.
        let eval_source_entry = GetEntryByName(
            snapshot,
            string::__Cr_c_str_const_e0295(&raw const eval_script_source),
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(HeapEntry::kString),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"eval_source_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const eval_source_entry,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1053,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTREQ(
                &raw mut gtest_ar,
                c"eval_script_source.c_str()".as_ptr(),
                c"eval_source_entry->name()".as_ptr(),
                string::__Cr_c_str_const_e0295(&raw const eval_script_source),
                HeapEntry::name(eval_source_entry),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1054,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        let eval_script_truncated = GetBoolEdge(eval_source_entry, c"truncated".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    eval_script_truncated.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_26, string);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        1057,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_26.p(),
                                &raw const gtest_are_.assertion_result,
                                c"eval_script_truncated.has_value()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_26.live()
                        }),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        // Regular long string should be truncated to 1024 characters.
        let mut expected_truncated_regular = rt::room!(string);
        string::__Cr_substr_usize_usize_const_bd081(&raw mut expected_truncated_regular, regular_content, 0, 1024);
        let _expected_truncated_regular = rt::guard(&raw mut expected_truncated_regular);
        let regular_string_entry = GetEntryByName(
            snapshot,
            string::__Cr_c_str_const_e0295(&raw const expected_truncated_regular),
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(HeapEntry::kString),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"regular_string_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const regular_string_entry,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor(
                        t_29.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1063,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
                return;
            }
        }
        let mut regular_truncated = GetBoolEdge(regular_string_entry, c"truncated".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    regular_truncated.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_33, string);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_32.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        1067,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_33.p(),
                                &raw const gtest_are_.assertion_result,
                                c"regular_truncated.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_33.live()
                        }),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(*__Cr_optional_15d95::<bool>::__Cr_value_f7c19(
                    &raw mut regular_truncated,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_37, string);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        1068,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_37.p(),
                                &raw const gtest_are_.assertion_result,
                                c"regular_truncated.value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_37.live()
                        }),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
    }
}

pub static HeapSnapshotTest_ScriptSourceStringsUntruncated_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotTest_ScriptSourceStringsUntruncated_Test_test_info_() {
    *HeapSnapshotTest_ScriptSourceStringsUntruncated_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0d04);
        string::ctor_0(t_1.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ScriptSourceStringsUntruncated".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1022,
                );
                t_2.live()
            },
            GetTypeId_HeapSnapshotTest(),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                1022,
            ),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                1022,
            ),
            unique_ptr_0d04::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotTest_ScriptSourceStringsUntruncated_Test>>(
                    TestFactoryImpl::<HeapSnapshotTest_ScriptSourceStringsUntruncated_Test>::internal_new_a2017(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTest_ScriptSourceStringsUntruncated_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotTest::dtor(this as *mut HeapSnapshotTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_WasmStructAndCustomMapReferences_Test {
    pub base: HeapSnapshotTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest_WasmStructAndCustomMapReferences_Test_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTest_WasmStructAndCustomMapReferences_Test),
    pub delete: unsafe fn(*mut HeapSnapshotTest_WasmStructAndCustomMapReferences_Test),
    pub SetUp: unsafe fn(*mut HeapSnapshotTest_WasmStructAndCustomMapReferences_Test),
    pub TearDown: unsafe fn(*mut HeapSnapshotTest_WasmStructAndCustomMapReferences_Test),
    pub TestBody: unsafe fn(*mut HeapSnapshotTest_WasmStructAndCustomMapReferences_Test),
    pub Setup: unsafe fn(
        *mut HeapSnapshotTest_WasmStructAndCustomMapReferences_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapSnapshotTest_WasmStructAndCustomMapReferences_Test_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTest_WasmStructAndCustomMapReferences_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTest_WasmStructAndCustomMapReferences_Test_vtable {
        destroy: HeapSnapshotTest_WasmStructAndCustomMapReferences_Test::dtor,
        delete: |p0| unsafe {
            HeapSnapshotTest_WasmStructAndCustomMapReferences_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapSnapshotTest_WasmStructAndCustomMapReferences_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapSnapshotTest_WasmStructAndCustomMapReferences_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapSnapshotTest::ctor(this as *mut HeapSnapshotTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapSnapshotTest_WasmStructAndCustomMapReferences_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(merged_descriptors, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            merged_descriptors,
            &raw mut (*v8_flags.p()).wasm_merged_descriptors,
            true,
        );
        let _merged_descriptors = rt::guard(merged_descriptors);
        let _scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        rt::local!(module, WasmModule);
        WasmModule::ctor(module);
        let _module = rt::guard(module);
        // Type 0: regular struct (described by Type 1) with an i32 and an externref.
        let mut struct_builder = StructTypeBase_BuilderImpl_StructType_95ee::new_WasmModuleSignatureStorage_ptr(
            &raw mut (*module).signature_storage,
            2,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        StructTypeBase_BuilderImpl_StructType_95ee::AddField(
            &raw mut struct_builder,
            kWasmI32.to_ValueType(),
            false,
            0,
        );
        StructTypeBase_BuilderImpl_StructType_95ee::AddField(
            &raw mut struct_builder,
            kWasmExternRef.base.to_ValueType(),
            false,
            0,
        );
        let struct_type = StructTypeBase_BuilderImpl_StructType_95ee::wasm_Build_ComputeOffsets_11f0c(
            &raw mut struct_builder,
            kComputeOffsets,
        ) as *const StructType;
        let mut struct_def = TypeDefinition::new_StructType_ptr(
            struct_type,
            kNoSuperType,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        struct_def.descriptor = ModuleTypeIndex { base: TypeIndex { index: 1 } };
        WasmModule::AddTypeForTesting(module, struct_def);
        // Type 1: descriptor struct (describes Type 0) with an i64 and an externref.
        let mut desc_builder = StructTypeBase_BuilderImpl_StructType_95ee::new_WasmModuleSignatureStorage_ptr(
            &raw mut (*module).signature_storage,
            2,
            true,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        StructTypeBase_BuilderImpl_StructType_95ee::AddField(&raw mut desc_builder, kWasmI64.to_ValueType(), false, 0);
        StructTypeBase_BuilderImpl_StructType_95ee::AddField(
            &raw mut desc_builder,
            kWasmExternRef.base.to_ValueType(),
            false,
            0,
        );
        let desc_type = StructTypeBase_BuilderImpl_StructType_95ee::wasm_Build_ComputeOffsets_11f0c(
            &raw mut desc_builder,
            kComputeOffsets,
        ) as *const StructType;
        let mut desc_def = TypeDefinition::new_StructType_ptr(
            desc_type,
            kNoSuperType,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        desc_def.describes = ModuleTypeIndex { base: TypeIndex { index: 0 } };
        WasmModule::AddTypeForTesting(module, desc_def);
        TypeCanonicalizer::AddRecursiveGroup_WasmModule_ptr(GetTypeCanonicalizer(), module, 2);
        let struct_canon_index =
            WasmModule::canonical_type_id(module, ModuleTypeIndex { base: TypeIndex { index: 0 } });
        let desc_canon_index = WasmModule::canonical_type_id(module, ModuleTypeIndex { base: TypeIndex { index: 1 } });
        let struct_map = CreateStructMap(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            struct_canon_index,
            DirectHandle::<Map>::new(),
            0,
            DirectHandle::<NativeContext>::new(),
        );
        let desc_map = CreateStructMap(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            desc_canon_index,
            DirectHandle::<Map>::new(),
            0,
            DirectHandle::<NativeContext>::new(),
        );
        let struct_ref_target = Factory::NewJSObjectWithNullProto(factory);
        let desc_ref_target = Factory::NewJSObjectWithNullProto(factory);
        let custom_map = Factory::NewWasmCustomMapUninitialized(
            factory,
            desc_type,
            struct_canon_index,
            WasmStruct::Size(struct_type),
            instance_types::WASM_STRUCT_TYPE,
            struct_map,
            1,
            desc_map,
        );
        base_WriteUnalignedValue_usize_T_53_e5471::<isize>(
            WasmCustomMap::RawFieldAddress(
                custom_map.internal_op_arrow_const_e867b().op_arrow(),
                StructTypeBase::field_offset(desc_type as *const StructTypeBase, 0) as i32,
            ),
            9876543210,
        );
        let ref_offset = WasmCustomMap::kHeaderSize
            .wrapping_add(StructTypeBase::field_offset(desc_type as *const StructTypeBase, 1) as i32);
        TaggedField_Object::store_Tagged_HeapObject_i32_Tagged_Object(
            custom_map.internal_op_deref_const_a21ff().base,
            ref_offset,
            Tagged_Object::new_TaggedImpl_1_usize(desc_ref_target.internal_op_deref_const_a21ff().base.base),
        );
        WriteBarrier::ForValue_Tagged_HeapObject::<JSObject>(
            custom_map.internal_op_deref_const_a21ff().base,
            HeapObject::RawMaybeWeakField(
                custom_map.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
                ref_offset,
            ),
            desc_ref_target.internal_op_deref_const_a21ff(),
            UPDATE_WRITE_BARRIER,
        );
        let mut struct_fields = rt::room!([WasmValue; 2]);
        WasmValue::ctor_i32(&raw mut struct_fields as *mut WasmValue, 42);
        WasmValue::ctor_DirectHandle_Object(
            (&raw mut struct_fields as *mut WasmValue).add(1),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(struct_ref_target),
            CanonicalValueType { base: kWasmExternRef.base.base },
        );
        let wasm_struct = Factory::NewWasmStruct(
            factory,
            struct_type,
            &raw mut struct_fields as *mut WasmValue,
            DirectHandle::<Map>::internal_new_T_674_84c5b::<WasmCustomMap>(custom_map),
        );
        let snapshot = HeapSnapshotTest::TakeHeapSnapshot(this as *mut HeapSnapshotTest);
        // Verify WasmStruct entry and its field edges.
        let struct_entry = GetEntryFor_Tagged_HeapObject(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            snapshot,
            wasm_struct.internal_op_deref_const_6bcd5().base,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"struct_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const struct_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let struct_field0 = GetNamedEdge(struct_entry, c"$field0".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"struct_field0".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const struct_field0,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kInternal".as_ptr(),
                c"struct_field0->type()".as_ptr(),
                &HeapGraphEdge::kInternal,
                &HeapGraphEdge::type_(struct_field0),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"HeapEntry::kString".as_ptr(),
                c"struct_field0->to()->type()".as_ptr(),
                &HeapEntry::kString,
                &HeapEntry::type_(HeapGraphEdge::to(struct_field0)),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTREQ(
                &raw mut gtest_ar,
                c"\"42\"".as_ptr(),
                c"struct_field0->to()->name()".as_ptr(),
                c"42".as_ptr(),
                HeapEntry::name(HeapGraphEdge::to(struct_field0)),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1148,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        let struct_ref_entry = GetEntryFor_Tagged_HeapObject(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            snapshot,
            struct_ref_target.internal_op_deref_const_a21ff().base,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"struct_ref_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const struct_ref_entry,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1152,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
                return;
            }
        }
        let struct_field1 = GetNamedEdge(struct_entry, c"$field1".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"struct_field1".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const struct_field1,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kProperty".as_ptr(),
                c"struct_field1->type()".as_ptr(),
                &HeapGraphEdge::kProperty,
                &HeapGraphEdge::type_(struct_field1),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_1ea39::<HeapEntry>(
                &raw mut gtest_ar,
                c"struct_ref_entry".as_ptr(),
                c"struct_field1->to()".as_ptr(),
                &raw const struct_ref_entry,
                &HeapGraphEdge::to(struct_field1),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        // Verify WasmCustomMap entry and its field edges.
        let custom_map_entry = GetEntryFor_Tagged_HeapObject(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            snapshot,
            custom_map.internal_op_deref_const_a21ff().base,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"custom_map_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const custom_map_entry,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
                return;
            }
        }
        let desc_field0 = GetNamedEdge(custom_map_entry, c"$field0".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"desc_field0".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const desc_field0,
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kInternal".as_ptr(),
                c"desc_field0->type()".as_ptr(),
                &HeapGraphEdge::kInternal,
                &HeapGraphEdge::type_(desc_field0),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1165,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"HeapEntry::kString".as_ptr(),
                c"desc_field0->to()->type()".as_ptr(),
                &HeapEntry::kString,
                &HeapEntry::type_(HeapGraphEdge::to(desc_field0)),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTREQ(
                &raw mut gtest_ar,
                c"\"9876543210\"".as_ptr(),
                c"desc_field0->to()->name()".as_ptr(),
                c"9876543210".as_ptr(),
                HeapEntry::name(HeapGraphEdge::to(desc_field0)),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        let desc_ref_entry = GetEntryFor_Tagged_HeapObject(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            snapshot,
            desc_ref_target.internal_op_deref_const_a21ff().base,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"desc_ref_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const desc_ref_entry,
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
                return;
            }
        }
        let desc_field1 = GetNamedEdge(custom_map_entry, c"$field1".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"desc_field1".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const desc_field1,
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kProperty".as_ptr(),
                c"desc_field1->type()".as_ptr(),
                &HeapGraphEdge::kProperty,
                &HeapGraphEdge::type_(desc_field1),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1174,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_1ea39::<HeapEntry>(
                &raw mut gtest_ar,
                c"desc_ref_entry".as_ptr(),
                c"desc_field1->to()".as_ptr(),
                &raw const desc_ref_entry,
                &HeapGraphEdge::to(desc_field1),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1175,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
    }
}

pub static HeapSnapshotTest_WasmStructAndCustomMapReferences_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HeapSnapshotTest_WasmStructAndCustomMapReferences_Test_test_info_() {
    *HeapSnapshotTest_WasmStructAndCustomMapReferences_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8b6f);
        string::ctor_0(t_1.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmStructAndCustomMapReferences".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1072,
                );
                t_2.live()
            },
            GetTypeId_HeapSnapshotTest(),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                1072,
            ),
            SuiteApiResolver::<HeapSnapshotTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                1072,
            ),
            unique_ptr_8b6f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapSnapshotTest_WasmStructAndCustomMapReferences_Test>>(
                    TestFactoryImpl::<HeapSnapshotTest_WasmStructAndCustomMapReferences_Test>::internal_new_52056(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTest_WasmStructAndCustomMapReferences_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapSnapshotTest::dtor(this as *mut HeapSnapshotTest); }
}
