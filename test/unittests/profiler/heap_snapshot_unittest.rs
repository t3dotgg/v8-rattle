// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/profiler/heap-snapshot-unittest.cc

use crate::instance_types;
use crate::imports::{
    construct_10, construct_copy_value, construct_from_value_type, index, new_char_reader, size_2, strcmp, strncmp,
};
use crate::include::{v8_local_handle, v8_value};
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_isolate::IsolateScope;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_message::{ScriptOrigin, ScriptOriginOptions};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_profiler::{HeapSnapshotOptions, UNKNOWN_OBJECT_ID_STATIC};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::lib::deque::{DequeIteratorHeapEntryRef, deque, eq};
use crate::lib::json::reader::{CharReaderBuilder, CharReaderVtable};
use crate::lib::json::value::{NULL_VALUE, Value};
use crate::lib::memory::{
    UniquePtrCharReader, UniquePtrHeapSnapshotSharedHeapTestClientIsolateSnapshotTest,
    UniquePtrHeapSnapshotSharedHeapTestMainIsolateSnapshotTest, UniquePtrHeapSnapshotTestBlockContextVariablesTest,
    UniquePtrHeapSnapshotTestCatchContextVariablesTest, UniquePtrHeapSnapshotTestContextGroupingByScopeInfoTest,
    UniquePtrHeapSnapshotTestEmptyTest, UniquePtrHeapSnapshotTestEphemeronHashTableEdgesTest,
    UniquePtrHeapSnapshotTestForOfLoopBlockContextVariablesTest, UniquePtrHeapSnapshotTestFunctionContextVariablesTest,
    UniquePtrHeapSnapshotTestInstructionStreamReferencesTest, UniquePtrHeapSnapshotTestLongScriptNameTest,
    UniquePtrHeapSnapshotTestNativeContextGlobalVariableTest,
    UniquePtrHeapSnapshotTestPositionOnSharedFunctionInfoTest,
    UniquePtrHeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnGCTest,
    UniquePtrHeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshotTest,
    UniquePtrHeapSnapshotTestScopeInfoPropertiesTest, UniquePtrHeapSnapshotTestScriptContextVariablesTest,
    UniquePtrHeapSnapshotTestScriptMetadataTest, UniquePtrHeapSnapshotTestScriptNameTest,
    UniquePtrHeapSnapshotTestScriptSourceStringsUntruncatedTest, UniquePtrHeapSnapshotTestSlicedStringOffsetTest,
    UniquePtrHeapSnapshotTestSloppyEvalContextVariablesTest, UniquePtrHeapSnapshotTestStringPropertiesTest,
    UniquePtrHeapSnapshotTestStringTableRootsAreWeakTest,
    UniquePtrHeapSnapshotTestWasmStructAndCustomMapReferencesTest, allocator, make_unique,
};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::string::{CharTraitsI8, add_move_move, add_move_str, add_str, add_str_move, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{IGNORE_STATIC, __ignore_type};
use crate::lib::vector::VectorWasmType;
use crate::opaque::SharedFlagTag;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check_eq_2, check_not_null, v8_fatal};
use crate::src::base::macros::arraysize;
use crate::src::base::memory::write_unaligned_value;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::ConstVector;
use crate::src::common::globals::{AllocationHint, AllocationType, NewJSObjectType, ScopeType};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::script;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_object::{HeapObject, is_script};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_collection::{JSWeakCollection, JSWeakMap};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::script::ScriptCompilationState;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::objects::tagged_field::TaggedField;
use crate::src::objects::visitors::Root;
use crate::src::profiler::heap_profiler::HeapProfiler;
use crate::src::profiler::heap_snapshot_generator::{
    HeapEntry, HeapEntryType, HeapGraphEdge, HeapGraphEdgeType, HeapObjectsMap, HeapSnapshot,
};
use crate::src::wasm::canonical_types::{TypeCanonicalizer, get_type_canonicalizer};
use crate::src::wasm::struct_types::{
    ComputeOffsets, StructType, StructTypeBase, StructTypeBaseBuilderImplStructTypeWasmModuleSignatureStorage,
};
use crate::src::wasm::value_type::{
    CanonicalValueType, ModuleTypeIndex, NO_SUPER_TYPE, TypeIndex, WASM_EXTERN_REF, WASM_I32, WASM_I64,
};
use crate::src::wasm::wasm_module::{TypeDefinition, WasmModule};
use crate::src::wasm::wasm_objects::{WasmCustomMap, WasmStruct, create_struct_map};
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_gt_i32, cmp_helper_gt_usize_u32, cmp_helper_ne_u32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_heap_snapshot_test, get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin,
};
use crate::test_::unittests::profiler::heap_snapshot_utils::{
    find_first_edge_to, get_bool_edge, get_entry_by_name, get_entry_for_heap_object, get_int_edge, get_named_edge,
    has_named_edge,
};
use crate::test_::unittests::test_utils::{
    CountersMode, IsolateWrapper, WithContextMixinVtable, WithInternalIsolateMixin,
    WithIsolateMixinTestJSSharedMemoryWithPlatform, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne, cmp_helper_ne_mutrtcvoid,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, SuiteApiResolverTestJSSharedMemoryWithIsolate, TestFactoryBase,
    TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    cmp_helper_streq, cmp_helper_strne, get_bool_assertion_failure_message, make_and_register_test_info,
};
use crate::third_party::libc__::src::src::string::to_string_u32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithHeapSnapshot {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl WithHeapSnapshot {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const WITH_HEAP_SNAPSHOT_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }

    #[inline]
    pub unsafe fn take_heap_snapshot(this: *mut Self) -> *mut HeapSnapshot {
        let heap_profiler = Heap::heap_profiler(Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let options = HeapSnapshotOptions::new();
        HeapProfiler::take_snapshot(heap_profiler, options)
    }

    #[inline]
    pub unsafe fn take_heap_snapshot_json(ret: *mut Value, this: *mut Self) {
        let heap_profiler = Heap::heap_profiler(Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let options = HeapSnapshotOptions::new();
        rt::object!(basic_string<i8>, raw_json = HeapProfiler::take_snapshot_to_string(heap_profiler, options));
        construct_from_value_type(ret, NULL_VALUE);
        let _root = rt::guard(ret);
        rt::object!(CharReaderBuilder, builder = construct_10());
        rt::scoped!(UniquePtrCharReader, reader = UniquePtrCharReader::with_p(new_char_reader(builder)));
        let object = reader.arrow();
        rt::check!(
            ((**(object as *const *const CharReaderVtable)).parse)(
                object,
                <basic_string<i8>>::c_str(raw_json),
                <basic_string<i8>>::c_str(raw_json).add(<basic_string<i8>>::size(raw_json)),
                ret,
                std::ptr::null_mut::<basic_string<i8>>()
            ),
            v8_fatal,
            c"reader->parse(raw_json.c_str(), raw_json.c_str() + raw_json.size(), &root, nullptr)"
        );
        core::mem::forget(_root);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithHeapSnapshotVtable {
    pub destroy: unsafe fn(*mut WithHeapSnapshot),
    pub delete: unsafe fn(*mut WithHeapSnapshot),
    pub set_up: unsafe fn(*mut WithHeapSnapshot),
    pub tear_down: unsafe fn(*mut WithHeapSnapshot),
    pub test_body: unsafe fn(*mut WithHeapSnapshot),
    pub setup: unsafe fn(*mut WithHeapSnapshot) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_HEAP_SNAPSHOT_VTABLE: rt::Const<(rt::VTable<WithHeapSnapshotVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithHeapSnapshotVtable {
        destroy: WithHeapSnapshot::destroy,
        delete: |p0| unsafe {
            WithHeapSnapshot::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestEmptyTest {
    pub base: WithHeapSnapshot,
}

impl HeapSnapshotTestEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut root = rt::room!(Value);
        WithHeapSnapshot::take_heap_snapshot_json(&raw mut root, this as *mut WithHeapSnapshot);
        let _root = rt::guard(&raw mut root);
        rt::object!(
            Value,
            meta = construct_copy_value(index(index(&raw mut root, c"snapshot".as_ptr()), c"meta".as_ptr()))
        );
        check_eq_2!(
            size_2(index(meta, c"node_fields".as_ptr())),
            size_2(index(meta, c"node_types".as_ptr())),
            c"meta[\"node_fields\"].size() == meta[\"node_types\"].size()"
        );
        check_eq_2!(
            size_2(index(meta, c"edge_fields".as_ptr())),
            size_2(index(meta, c"edge_types".as_ptr())),
            c"meta[\"edge_fields\"].size() == meta[\"edge_types\"].size()"
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrHeapSnapshotTestEmptyTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"Empty".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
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
                get_type_id_heap_snapshot_test(),
                SuiteApiResolver::<WithHeapSnapshot>::get_set_up_case_or_suite(
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                    55,
                ),
                SuiteApiResolver::<WithHeapSnapshot>::get_tear_down_case_or_suite(
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                    55,
                ),
                UniquePtrHeapSnapshotTestEmptyTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotTestEmptyTest>>(
                        TestFactoryImplVtable::<HeapSnapshotTestEmptyTest>::new_heap_snapshot_test_empty_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl HeapSnapshotTestEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapSnapshot::construct(this as *mut WithHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_TEST_EMPTY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithHeapSnapshot::destroy(this as *mut WithHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestEmptyTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTestEmptyTest),
    pub delete: unsafe fn(*mut HeapSnapshotTestEmptyTest),
    pub set_up: unsafe fn(*mut HeapSnapshotTestEmptyTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotTestEmptyTest),
    pub test_body: unsafe fn(*mut HeapSnapshotTestEmptyTest),
    pub setup: unsafe fn(*mut HeapSnapshotTestEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_TEST_EMPTY_TEST_VTABLE: rt::Const<(rt::VTable<HeapSnapshotTestEmptyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapSnapshotTestEmptyTestVtable {
            destroy: HeapSnapshotTestEmptyTest::destroy,
            delete: |p0| unsafe {
                HeapSnapshotTestEmptyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HeapSnapshotTestEmptyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestStringTableRootsAreWeakTest {
    pub base: WithHeapSnapshot,
}

impl HeapSnapshotTestStringTableRootsAreWeakTest {
    pub unsafe fn test_body(this: *mut Self) {
        let snapshot = WithHeapSnapshot::take_heap_snapshot(this as *mut WithHeapSnapshot);
        let string_table_entry = HeapSnapshot::gc_subroot(snapshot, Root::StringTable) as *const HeapEntry;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"string_table_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const string_table_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_i32(
                &raw mut gtest_ar,
                c"string_table_entry->children_count()".as_ptr(),
                c"0".as_ptr(),
                &HeapEntry::children_count(string_table_entry),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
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
                EqHelper::compare::<HeapGraphEdgeType, HeapGraphEdgeType>(
                    &raw mut gtest_ar,
                    c"HeapGraphEdge::kWeak".as_ptr(),
                    c"edge->type()".as_ptr(),
                    &HeapGraphEdgeType::Weak,
                    &HeapGraphEdge::type_(edge),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            72,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i += 1;
        }
    }
}

pub static HEAP_SNAPSHOT_TEST_STRING_TABLE_ROOTS_ARE_WEAK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_string_table_roots_are_weak_test_test_info() {
    *HEAP_SNAPSHOT_TEST_STRING_TABLE_ROOTS_ARE_WEAK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotTestStringTableRootsAreWeakTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StringTableRootsAreWeak".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_heap_snapshot_test(),
            SuiteApiResolver::<WithHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                63,
            ),
            SuiteApiResolver::<WithHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                63,
            ),
            UniquePtrHeapSnapshotTestStringTableRootsAreWeakTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotTestStringTableRootsAreWeakTest>>(TestFactoryImplVtable::<HeapSnapshotTestStringTableRootsAreWeakTest>::new_heap_snapshot_test_string_table_roots_are_weak_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTestStringTableRootsAreWeakTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapSnapshot::construct(this as *mut WithHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_TEST_STRING_TABLE_ROOTS_ARE_WEAK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithHeapSnapshot::destroy(this as *mut WithHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestStringTableRootsAreWeakTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTestStringTableRootsAreWeakTest),
    pub delete: unsafe fn(*mut HeapSnapshotTestStringTableRootsAreWeakTest),
    pub set_up: unsafe fn(*mut HeapSnapshotTestStringTableRootsAreWeakTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotTestStringTableRootsAreWeakTest),
    pub test_body: unsafe fn(*mut HeapSnapshotTestStringTableRootsAreWeakTest),
    pub setup: unsafe fn(*mut HeapSnapshotTestStringTableRootsAreWeakTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_TEST_STRING_TABLE_ROOTS_ARE_WEAK_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTestStringTableRootsAreWeakTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTestStringTableRootsAreWeakTestVtable {
        destroy: HeapSnapshotTestStringTableRootsAreWeakTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotTestStringTableRootsAreWeakTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotTestStringTableRootsAreWeakTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestPositionOnSharedFunctionInfoTest {
    pub base: WithHeapSnapshot,
}

impl HeapSnapshotTestPositionOnSharedFunctionInfoTest {
    pub unsafe fn test_body(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"globalThis.lazy = function lazy(x) { return x - 1; }\nglobalThis.compiled = function compiled(x) { ()=>x; return x + 1; }\ncompiled(1)".as_ptr());
        let snapshot = WithHeapSnapshot::take_heap_snapshot(this as *mut WithHeapSnapshot);
        let mut compiled: *const HeapEntry = std::ptr::null::<HeapEntry>();
        let mut lazy: *const HeapEntry = std::ptr::null::<HeapEntry>();
        let range = HeapSnapshot::entries(snapshot);
        let mut begin = deque::<HeapEntry>::begin::<12>(range);
        let end = deque::<HeapEntry>::end::<12>(range);
        while !eq::<HeapEntry>(begin, end) {
            let entry = begin.deref() as *const HeapEntry;
            if matches!(HeapEntry::type_(entry), HeapEntryType::Closure) {
                if strcmp(HeapEntry::name(entry), c"compiled".as_ptr()) == 0 {
                    compiled = entry;
                } else if strcmp(HeapEntry::name(entry), c"lazy".as_ptr()) == 0 {
                    lazy = entry;
                }
            }
            DequeIteratorHeapEntryRef::inc::<12>(&raw mut begin);
        }
        check_not_null!(compiled, c"(compiled) != nullptr");
        check_not_null!(lazy, c"(lazy) != nullptr");
        // Find references to shared function info.
        let compiled_sfi_edge = get_named_edge(compiled, c"shared".as_ptr());
        check_not_null!(compiled_sfi_edge, c"(compiled_sfi_edge) != nullptr");
        let compiled_sfi = HeapGraphEdge::to(compiled_sfi_edge) as *const HeapEntry;
        let lazy_sfi_edge = get_named_edge(lazy, c"shared".as_ptr());
        check_not_null!(lazy_sfi_edge, c"(lazy_sfi_edge) != nullptr");
        let lazy_sfi = HeapGraphEdge::to(lazy_sfi_edge) as *const HeapEntry;
        // Check that start_position and end_position edges exist on compiled_sfi.
        let mut start_position = get_int_edge(compiled_sfi, c"start_position".as_ptr());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(start_position.base.base.base.base.base.has_value()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        111,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"start_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"92".as_ptr(),
                c"start_position.value()".as_ptr(),
                &92,
                optional::<i32>::value_mut(&raw mut start_position),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        112,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut end_position = get_int_edge(compiled_sfi, c"end_position".as_ptr());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(end_position.base.base.base.base.base.has_value()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        115,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"end_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"120".as_ptr(),
                c"end_position.value()".as_ptr(),
                &120,
                optional::<i32>::value_mut(&raw mut end_position),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        116,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut lazy_start_position = get_int_edge(lazy_sfi, c"start_position".as_ptr());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        lazy_start_position.base.base.base.base.base.has_value()
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        120,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"lazy_start_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"31".as_ptr(),
                c"lazy_start_position.value()".as_ptr(),
                &31,
                optional::<i32>::value_mut(&raw mut lazy_start_position),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut lazy_end_position = get_int_edge(lazy_sfi, c"end_position".as_ptr());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        lazy_end_position.base.base.base.base.base.has_value()
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        124,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"lazy_end_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"52".as_ptr(),
                c"lazy_end_position.value()".as_ptr(),
                &52,
                optional::<i32>::value_mut(&raw mut lazy_end_position),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        125,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_SNAPSHOT_TEST_POSITION_ON_SHARED_FUNCTION_INFO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_position_on_shared_function_info_test_test_info() {
    *HEAP_SNAPSHOT_TEST_POSITION_ON_SHARED_FUNCTION_INFO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotTestPositionOnSharedFunctionInfoTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PositionOnSharedFunctionInfo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_heap_snapshot_test(),
            SuiteApiResolver::<WithHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<WithHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                78,
            ),
            UniquePtrHeapSnapshotTestPositionOnSharedFunctionInfoTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotTestPositionOnSharedFunctionInfoTest>>(TestFactoryImplVtable::<HeapSnapshotTestPositionOnSharedFunctionInfoTest>::new_heap_snapshot_test_position_on_shared_function_info_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTestPositionOnSharedFunctionInfoTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapSnapshot::construct(this as *mut WithHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_TEST_POSITION_ON_SHARED_FUNCTION_INFO_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithHeapSnapshot::destroy(this as *mut WithHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestPositionOnSharedFunctionInfoTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTestPositionOnSharedFunctionInfoTest),
    pub delete: unsafe fn(*mut HeapSnapshotTestPositionOnSharedFunctionInfoTest),
    pub set_up: unsafe fn(*mut HeapSnapshotTestPositionOnSharedFunctionInfoTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotTestPositionOnSharedFunctionInfoTest),
    pub test_body: unsafe fn(*mut HeapSnapshotTestPositionOnSharedFunctionInfoTest),
    pub setup: unsafe fn(*mut HeapSnapshotTestPositionOnSharedFunctionInfoTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_TEST_POSITION_ON_SHARED_FUNCTION_INFO_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTestPositionOnSharedFunctionInfoTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTestPositionOnSharedFunctionInfoTestVtable {
        destroy: HeapSnapshotTestPositionOnSharedFunctionInfoTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotTestPositionOnSharedFunctionInfoTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotTestPositionOnSharedFunctionInfoTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestContextGroupingByScopeInfoTest {
    pub base: WithHeapSnapshot,
}

impl HeapSnapshotTestContextGroupingByScopeInfoTest {
    pub unsafe fn test_body(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"function factory() {\n  let x = 1;\n  return function closure() { return x; };\n}\nglobalThis.f1 = factory();\nglobalThis.f2 = factory();\n".as_ptr());
        let snapshot = WithHeapSnapshot::take_heap_snapshot(this as *mut WithHeapSnapshot);
        let mut closure: *const HeapEntry = std::ptr::null::<HeapEntry>();
        let range = HeapSnapshot::entries(snapshot);
        let mut begin = deque::<HeapEntry>::begin::<12>(range);
        let end = deque::<HeapEntry>::end::<12>(range);
        while !eq::<HeapEntry>(begin, end) {
            let entry = begin.deref() as *const HeapEntry;
            if matches!(HeapEntry::type_(entry), HeapEntryType::Closure)
                && strcmp(HeapEntry::name(entry), c"closure".as_ptr()) == 0
            {
                closure = entry;
                break;
            }
            DequeIteratorHeapEntryRef::inc::<12>(&raw mut begin);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"closure".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const closure,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let context_edge = get_named_edge(closure, c"context".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"context_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const context_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        149,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let context_entry = HeapGraphEdge::to(context_edge) as *const HeapEntry;
        let scope_info_edge = get_named_edge(context_entry, c"scope_info".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"scope_info_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const scope_info_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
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
        let mut begin_2 = deque::<HeapEntry>::begin::<12>(range_2);
        let end_2 = deque::<HeapEntry>::end::<12>(range_2);
        while !eq::<HeapEntry>(begin_2, end_2) {
            let entry = begin_2.deref() as *const HeapEntry;
            if strcmp(HeapEntry::name(entry), expected_name as *const i8) == 0 {
                count = count.wrapping_add(1);
            }
            DequeIteratorHeapEntryRef::inc::<12>(&raw mut begin_2);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"count".as_ptr(), c"2".as_ptr(), &raw const count, &2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_SNAPSHOT_TEST_CONTEXT_GROUPING_BY_SCOPE_INFO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_context_grouping_by_scope_info_test_test_info() {
    *HEAP_SNAPSHOT_TEST_CONTEXT_GROUPING_BY_SCOPE_INFO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotTestContextGroupingByScopeInfoTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ContextGroupingByScopeInfo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_heap_snapshot_test(),
            SuiteApiResolver::<WithHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                128,
            ),
            SuiteApiResolver::<WithHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                128,
            ),
            UniquePtrHeapSnapshotTestContextGroupingByScopeInfoTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotTestContextGroupingByScopeInfoTest>>(TestFactoryImplVtable::<HeapSnapshotTestContextGroupingByScopeInfoTest>::new_heap_snapshot_test_context_grouping_by_scope_info_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTestContextGroupingByScopeInfoTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapSnapshot::construct(this as *mut WithHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_TEST_CONTEXT_GROUPING_BY_SCOPE_INFO_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithHeapSnapshot::destroy(this as *mut WithHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestContextGroupingByScopeInfoTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTestContextGroupingByScopeInfoTest),
    pub delete: unsafe fn(*mut HeapSnapshotTestContextGroupingByScopeInfoTest),
    pub set_up: unsafe fn(*mut HeapSnapshotTestContextGroupingByScopeInfoTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotTestContextGroupingByScopeInfoTest),
    pub test_body: unsafe fn(*mut HeapSnapshotTestContextGroupingByScopeInfoTest),
    pub setup: unsafe fn(*mut HeapSnapshotTestContextGroupingByScopeInfoTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_TEST_CONTEXT_GROUPING_BY_SCOPE_INFO_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTestContextGroupingByScopeInfoTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTestContextGroupingByScopeInfoTestVtable {
        destroy: HeapSnapshotTestContextGroupingByScopeInfoTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotTestContextGroupingByScopeInfoTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotTestContextGroupingByScopeInfoTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestScopeInfoPropertiesTest {
    pub base: WithHeapSnapshot,
}

impl HeapSnapshotTestScopeInfoPropertiesTest {
    pub unsafe fn test_body(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"globalThis.f = function f_func(a, b) {\n  let x = a + b;\n  globalThis.g = function g_func(p1) { return x + p1; };\n}\nf(1, 2);\ng(3);".as_ptr());
        let snapshot = WithHeapSnapshot::take_heap_snapshot(this as *mut WithHeapSnapshot);
        let mut g_closure: *const HeapEntry = std::ptr::null::<HeapEntry>();
        let mut f_closure: *const HeapEntry = std::ptr::null::<HeapEntry>();
        let range = HeapSnapshot::entries(snapshot);
        let mut begin = deque::<HeapEntry>::begin::<12>(range);
        let end = deque::<HeapEntry>::end::<12>(range);
        while !eq::<HeapEntry>(begin, end) {
            let entry = begin.deref() as *const HeapEntry;
            if matches!(HeapEntry::type_(entry), HeapEntryType::Closure) {
                if strcmp(HeapEntry::name(entry), c"g_func".as_ptr()) == 0 {
                    g_closure = entry;
                } else if strcmp(HeapEntry::name(entry), c"f_func".as_ptr()) == 0 {
                    f_closure = entry;
                }
            }
            DequeIteratorHeapEntryRef::inc::<12>(&raw mut begin);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"g_closure".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const g_closure,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        191,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"f_closure".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const f_closure,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        192,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // Check g_func's ScopeInfo
        let sfi_edge = get_named_edge(g_closure, c"shared".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"sfi_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const sfi_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        197,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let sfi = HeapGraphEdge::to(sfi_edge) as *const HeapEntry;
        let scope_info_edge = get_named_edge(sfi, c"name_or_scope_info".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"scope_info_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const scope_info_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        202,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let scope_info = HeapGraphEdge::to(scope_info_edge) as *const HeapEntry;
        let mut scope_type = get_int_edge(scope_info, c"scope_type".as_ptr());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(scope_type.base.base.base.base.base.has_value()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        206,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scope_type.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ScopeType, i32>(
                &raw mut gtest_ar,
                c"v8::internal::FUNCTION_SCOPE".as_ptr(),
                c"scope_type.value()".as_ptr(),
                &ScopeType::FUNCTION_SCOPE,
                optional::<i32>::value_mut(&raw mut scope_type),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        207,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let scope_type_name_edge = get_named_edge(scope_info, c"scope_type_name".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"scope_type_name_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const scope_type_name_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        211,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_streq(
                &raw mut gtest_ar,
                c"\"FUNCTION_SCOPE\"".as_ptr(),
                c"scope_type_name_edge->to()->name()".as_ptr(),
                c"FUNCTION_SCOPE".as_ptr(),
                HeapEntry::name(HeapGraphEdge::to(scope_type_name_edge)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        212,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut scope_id = get_int_edge(scope_info, c"scope_id".as_ptr());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(scope_id.base.base.base.base.base.has_value()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        215,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scope_id.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        // scope id is the start position of that scope. So needs to be updated when
        // the script changes.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"88".as_ptr(),
                c"scope_id.value()".as_ptr(),
                &88,
                optional::<i32>::value_mut(&raw mut scope_id),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        218,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut parameter_count = get_int_edge(scope_info, c"parameter_count".as_ptr());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(parameter_count.base.base.base.base.base.has_value()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        222,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"parameter_count.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"parameter_count.value()".as_ptr(),
                &1,
                optional::<i32>::value_mut(&raw mut parameter_count),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        223,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut start_position = get_int_edge(scope_info, c"start_position".as_ptr());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(start_position.base.base.base.base.base.has_value()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        227,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"start_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"88".as_ptr(),
                c"start_position.value()".as_ptr(),
                &88,
                optional::<i32>::value_mut(&raw mut start_position),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        228,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut end_position = get_int_edge(scope_info, c"end_position".as_ptr());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(end_position.base.base.base.base.base.has_value()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        231,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"end_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"111".as_ptr(),
                c"end_position.value()".as_ptr(),
                &111,
                optional::<i32>::value_mut(&raw mut end_position),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        232,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut context_local_count = get_int_edge(scope_info, c"context_local_count".as_ptr());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        context_local_count.base.base.base.base.base.has_value()
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        236,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context_local_count.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"context_local_count.value()".as_ptr(),
                &0,
                optional::<i32>::value_mut(&raw mut context_local_count),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        237,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Check outer_scope_info points from g's ScopeInfo to f's ScopeInfo
        let f_sfi_edge = get_named_edge(f_closure, c"shared".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"f_sfi_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const f_sfi_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let f_scope_info =
            HeapGraphEdge::to(get_named_edge(HeapGraphEdge::to(f_sfi_edge), c"name_or_scope_info".as_ptr()))
                as *const HeapEntry;
        let outer_edge = get_named_edge(scope_info, c"outer_scope_info".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"outer_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const outer_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        247,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const HeapEntry, *mut HeapEntry>(
                &raw mut gtest_ar,
                c"f_scope_info".as_ptr(),
                c"outer_edge->to()".as_ptr(),
                &raw const f_scope_info,
                &HeapGraphEdge::to(outer_edge),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        248,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Check f_func's ScopeInfo
        let sfi_edge = get_named_edge(f_closure, c"shared".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"sfi_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const sfi_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        254,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let sfi = HeapGraphEdge::to(sfi_edge) as *const HeapEntry;
        let scope_info_edge = get_named_edge(sfi, c"name_or_scope_info".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"scope_info_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const scope_info_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let scope_info = HeapGraphEdge::to(scope_info_edge) as *const HeapEntry;
        let mut scope_type = get_int_edge(scope_info, c"scope_type".as_ptr());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(scope_type.base.base.base.base.base.has_value()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        263,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scope_type.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ScopeType, i32>(
                &raw mut gtest_ar,
                c"v8::internal::FUNCTION_SCOPE".as_ptr(),
                c"scope_type.value()".as_ptr(),
                &ScopeType::FUNCTION_SCOPE,
                optional::<i32>::value_mut(&raw mut scope_type),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        264,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let scope_type_name_edge = get_named_edge(scope_info, c"scope_type_name".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"scope_type_name_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const scope_type_name_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        268,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_streq(
                &raw mut gtest_ar,
                c"\"FUNCTION_SCOPE\"".as_ptr(),
                c"scope_type_name_edge->to()->name()".as_ptr(),
                c"FUNCTION_SCOPE".as_ptr(),
                HeapEntry::name(HeapGraphEdge::to(scope_type_name_edge)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        269,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut scope_id = get_int_edge(scope_info, c"scope_id".as_ptr());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(scope_id.base.base.base.base.base.has_value()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        272,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scope_id.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        // scope id is the start position of that scope. So needs to be updated when
        // the script changes.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"30".as_ptr(),
                c"scope_id.value()".as_ptr(),
                &30,
                optional::<i32>::value_mut(&raw mut scope_id),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        275,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut parameter_count = get_int_edge(scope_info, c"parameter_count".as_ptr());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(parameter_count.base.base.base.base.base.has_value()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        279,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"parameter_count.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"parameter_count.value()".as_ptr(),
                &2,
                optional::<i32>::value_mut(&raw mut parameter_count),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        280,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut start_position = get_int_edge(scope_info, c"start_position".as_ptr());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(start_position.base.base.base.base.base.has_value()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        284,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"start_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"30".as_ptr(),
                c"start_position.value()".as_ptr(),
                &30,
                optional::<i32>::value_mut(&raw mut start_position),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        285,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut end_position = get_int_edge(scope_info, c"end_position".as_ptr());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(end_position.base.base.base.base.base.has_value()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        288,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"end_position.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"114".as_ptr(),
                c"end_position.value()".as_ptr(),
                &114,
                optional::<i32>::value_mut(&raw mut end_position),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        289,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut context_local_count = get_int_edge(scope_info, c"context_local_count".as_ptr());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        context_local_count.base.base.base.base.base.has_value()
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        293,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context_local_count.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static HEAP_SNAPSHOT_TEST_SCOPE_INFO_PROPERTIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_scope_info_properties_test_test_info() {
    *HEAP_SNAPSHOT_TEST_SCOPE_INFO_PROPERTIES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotTestScopeInfoPropertiesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ScopeInfoProperties".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_heap_snapshot_test(),
            SuiteApiResolver::<WithHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                170,
            ),
            SuiteApiResolver::<WithHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                170,
            ),
            UniquePtrHeapSnapshotTestScopeInfoPropertiesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotTestScopeInfoPropertiesTest>>(TestFactoryImplVtable::<HeapSnapshotTestScopeInfoPropertiesTest>::new_heap_snapshot_test_scope_info_properties_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTestScopeInfoPropertiesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapSnapshot::construct(this as *mut WithHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_TEST_SCOPE_INFO_PROPERTIES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithHeapSnapshot::destroy(this as *mut WithHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestScopeInfoPropertiesTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTestScopeInfoPropertiesTest),
    pub delete: unsafe fn(*mut HeapSnapshotTestScopeInfoPropertiesTest),
    pub set_up: unsafe fn(*mut HeapSnapshotTestScopeInfoPropertiesTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotTestScopeInfoPropertiesTest),
    pub test_body: unsafe fn(*mut HeapSnapshotTestScopeInfoPropertiesTest),
    pub setup: unsafe fn(*mut HeapSnapshotTestScopeInfoPropertiesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_TEST_SCOPE_INFO_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTestScopeInfoPropertiesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTestScopeInfoPropertiesTestVtable {
        destroy: HeapSnapshotTestScopeInfoPropertiesTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotTestScopeInfoPropertiesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotTestScopeInfoPropertiesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnGCTest {
    pub base: WithHeapSnapshot,
}

impl HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnGCTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<i32>::set(&raw mut (*V8_FLAGS.p()).heap_snapshot_on_gc, 0);
        FlagValue::<*const i8>::set(&raw mut (*V8_FLAGS.p()).heap_snapshot_path, c"/dev/null".as_ptr());
        let heap_profiler = Heap::heap_profiler(Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                Isolate::heap(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            )
        );
        let tracked_address: usize;
        let tracked_id: u32;
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )));
            let tracked = Factory::new_js_object(
                factory,
                DirectHandle::<JSFunction>::from_handle(Isolate::object_function(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                ))),
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            );
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<Isolate>());
            tracked_address = HeapObject::address(tracked.arrow().arrow() as *const HeapObject);
            tracked_id = HeapProfiler::get_snapshot_object_id(
                heap_profiler,
                DirectHandle::<Object>::from_handle_js_object(tracked),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_u32(
                    &raw mut gtest_ar,
                    c"v8::HeapProfiler::kUnknownObjectId".as_ptr(),
                    c"tracked_id".as_ptr(),
                    UNKNOWN_OBJECT_ID_STATIC.p(),
                    &raw const tracked_id,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            317,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_u32(
                    &raw mut gtest_ar,
                    c"tracked_id".as_ptr(),
                    c"heap_profiler->heap_object_map()->FindEntry(tracked_address)".as_ptr(),
                    &raw const tracked_id,
                    &HeapObjectsMap::find_entry(HeapProfiler::heap_object_map(heap_profiler), tracked_address),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            319,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<Isolate>());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectsMap::contains_entry_with_id_for_testing(
                        HeapProfiler::heap_object_map(heap_profiler),
                        tracked_id
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        324,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap_profiler->heap_object_map()->ContainsEntryWithIdForTesting( tracked_id)"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"v8::HeapProfiler::kUnknownObjectId".as_ptr(),
                c"heap_profiler->heap_object_map()->FindEntry(tracked_address)".as_ptr(),
                UNKNOWN_OBJECT_ID_STATIC.p(),
                &HeapObjectsMap::find_entry(HeapProfiler::heap_object_map(heap_profiler), tracked_address),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        326,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_SNAPSHOT_TEST_REMOVED_OBJECT_IS_DROPPED_FROM_HEAP_OBJECTS_MAP_ON_GC_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_removed_object_is_dropped_from_heap_objects_map_on_gc_test_test_info() {
    *HEAP_SNAPSHOT_TEST_REMOVED_OBJECT_IS_DROPPED_FROM_HEAP_OBJECTS_MAP_ON_GC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnGCTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RemovedObjectIsDroppedFromHeapObjectsMapOnGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_heap_snapshot_test(),
            SuiteApiResolver::<WithHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                297,
            ),
            SuiteApiResolver::<WithHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                297,
            ),
            UniquePtrHeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnGCTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnGCTest>>(TestFactoryImplVtable::<HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnGCTest>::new_heap_snapshot_test_removed_object_is_dropped_from_heap_objects_map_on_gc_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnGCTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapSnapshot::construct(this as *mut WithHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_TEST_REMOVED_OBJECT_IS_DROPPED_FROM_HEAP_OBJECTS_MAP_ON_GC_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithHeapSnapshot::destroy(this as *mut WithHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnGCTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnGCTest),
    pub delete: unsafe fn(*mut HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnGCTest),
    pub set_up: unsafe fn(*mut HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnGCTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnGCTest),
    pub test_body: unsafe fn(*mut HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnGCTest),
    pub setup: unsafe fn(
        *mut HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnGCTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_TEST_REMOVED_OBJECT_IS_DROPPED_FROM_HEAP_OBJECTS_MAP_ON_GC_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnGCTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnGCTestVtable {
        destroy: HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnGCTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnGCTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnGCTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshotTest {
    pub base: WithHeapSnapshot,
}

impl HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshotTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap_profiler = Heap::heap_profiler(Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                Isolate::heap(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            )
        );
        let tracked_address: usize;
        let tracked_id: u32;
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )));
            let tracked = Factory::new_js_object(
                factory,
                DirectHandle::<JSFunction>::from_handle(Isolate::object_function(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                ))),
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            );
            WithHeapSnapshot::take_heap_snapshot(this as *mut WithHeapSnapshot);
            tracked_address = HeapObject::address(tracked.arrow().arrow() as *const HeapObject);
            tracked_id = HeapProfiler::get_snapshot_object_id(
                heap_profiler,
                DirectHandle::<Object>::from_handle_js_object(tracked),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_u32(
                    &raw mut gtest_ar,
                    c"v8::HeapProfiler::kUnknownObjectId".as_ptr(),
                    c"tracked_id".as_ptr(),
                    UNKNOWN_OBJECT_ID_STATIC.p(),
                    &raw const tracked_id,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            347,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_u32(
                    &raw mut gtest_ar,
                    c"tracked_id".as_ptr(),
                    c"heap_profiler->heap_object_map()->FindEntry(tracked_address)".as_ptr(),
                    &raw const tracked_id,
                    &HeapObjectsMap::find_entry(HeapProfiler::heap_object_map(heap_profiler), tracked_address),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            349,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        WithHeapSnapshot::take_heap_snapshot(this as *mut WithHeapSnapshot);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectsMap::contains_entry_with_id_for_testing(
                        HeapProfiler::heap_object_map(heap_profiler),
                        tracked_id
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        354,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap_profiler->heap_object_map()->ContainsEntryWithIdForTesting( tracked_id)"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"v8::HeapProfiler::kUnknownObjectId".as_ptr(),
                c"heap_profiler->heap_object_map()->FindEntry(tracked_address)".as_ptr(),
                UNKNOWN_OBJECT_ID_STATIC.p(),
                &HeapObjectsMap::find_entry(HeapProfiler::heap_object_map(heap_profiler), tracked_address),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        356,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_SNAPSHOT_TEST_REMOVED_OBJECT_IS_DROPPED_FROM_HEAP_OBJECTS_MAP_ON_TAKE_HEAP_SNAPSHOT_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_removed_object_is_dropped_from_heap_objects_map_on_take_heap_snapshot_test_test_info()
 {
    *HEAP_SNAPSHOT_TEST_REMOVED_OBJECT_IS_DROPPED_FROM_HEAP_OBJECTS_MAP_ON_TAKE_HEAP_SNAPSHOT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshotTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_heap_snapshot_test(),
            SuiteApiResolver::<WithHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                330,
            ),
            SuiteApiResolver::<WithHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                330,
            ),
            UniquePtrHeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshotTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshotTest>>(TestFactoryImplVtable::<HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshotTest>::new_heap_snapshot_test_removed_object_is_dropped_from_heap_objects_map_on_take_heap_snapshot_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshotTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapSnapshot::construct(this as *mut WithHeapSnapshot);
        *(this as *mut *const rt::Table) = &raw const HEAP_SNAPSHOT_TEST_REMOVED_OBJECT_IS_DROPPED_FROM_HEAP_OBJECTS_MAP_ON_TAKE_HEAP_SNAPSHOT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithHeapSnapshot::destroy(this as *mut WithHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshotTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshotTest),
    pub delete: unsafe fn(*mut HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshotTest),
    pub set_up: unsafe fn(*mut HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshotTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshotTest),
    pub test_body: unsafe fn(*mut HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshotTest),
    pub setup: unsafe fn(
        *mut HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshotTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_TEST_REMOVED_OBJECT_IS_DROPPED_FROM_HEAP_OBJECTS_MAP_ON_TAKE_HEAP_SNAPSHOT_TEST_VTABLE:
    rt::Const<(rt::VTable<HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshotTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshotTestVtable {
            destroy: HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshotTest::destroy,
            delete: |p0| unsafe {
                HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshotTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshotTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestStringPropertiesTest {
    pub base: WithHeapSnapshot,
}

impl HeapSnapshotTestStringPropertiesTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<u32>::set(&raw mut (*V8_FLAGS.p()).heap_snapshot_string_limit, 512);
        // Re-initialize StringsStorage to pick up the new flag value.
        HeapProfiler::delete_all_snapshots(Heap::heap_profiler(Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ))));
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let one_byte_str = FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            c"abc".as_ptr(),
            AllocationType::Young,
        );
        let mut two_byte_chars: [u16; 4] = [b'a' as u16, b'b' as u16, b'c' as u16, 0x1234];
        let two_byte_str = Factory::new_string_from_two_byte(
            factory,
            ConstVector::<u16>::with_data(&raw mut two_byte_chars as *const u16, arraysize!(two_byte_chars)),
            AllocationType::Young,
        )
        .to_handle_checked();
        rt::object!(long_chars = VectorWasmType::construct_with_x_2(600, &b'a'));
        let truncated_str = FactoryBase::<Factory>::new_string_from_one_byte(
            factory as *mut FactoryBase<Factory>,
            ConstVector::<u8>::with_data(VectorWasmType::data(long_chars), VectorWasmType::size(long_chars)),
            AllocationType::Young,
        )
        .to_handle_checked();
        rt::object!(cons_chars_a = VectorWasmType::construct_with_x_2(100, &b'a'));
        rt::object!(cons_chars_b = VectorWasmType::construct_with_x_2(100, &b'b'));
        let cons_part_a = FactoryBase::<Factory>::new_string_from_one_byte(
            factory as *mut FactoryBase<Factory>,
            ConstVector::<u8>::with_data(VectorWasmType::data(cons_chars_a), VectorWasmType::size(cons_chars_a)),
            AllocationType::Young,
        )
        .to_handle_checked();
        let cons_part_b = FactoryBase::<Factory>::new_string_from_one_byte(
            factory as *mut FactoryBase<Factory>,
            ConstVector::<u8>::with_data(VectorWasmType::data(cons_chars_b), VectorWasmType::size(cons_chars_b)),
            AllocationType::Young,
        )
        .to_handle_checked();
        let cons_str = FactoryBase::<Factory>::new_cons_string_left_handle(
            factory as *mut FactoryBase<Factory>,
            cons_part_a,
            cons_part_b,
            AllocationType::Young,
        )
        .to_handle_checked();
        let sliced_parent = FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            c"abcdefghijklmnopqrstuvwxyz".as_ptr(),
            AllocationType::Young,
        );
        let sliced_str =
            Factory::new_proper_sub_string(factory, DirectHandle::<String>::from_handle(sliced_parent), 2, 17);
        let snapshot = WithHeapSnapshot::take_heap_snapshot(this as *mut WithHeapSnapshot);
        let one_byte = get_entry_for_heap_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), snapshot, one_byte_str.deref().base);
        let two_byte = get_entry_for_heap_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), snapshot, two_byte_str.deref().base);
        let truncated = get_entry_for_heap_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), snapshot, truncated_str.deref().base);
        let cons = get_entry_for_heap_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), snapshot, cons_str.deref().base);
        let sliced = get_entry_for_heap_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), snapshot, sliced_str.deref().base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"one_byte".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const one_byte,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        411,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_optional::<i32, i32>(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"GetIntEdge(one_byte, \"length\")".as_ptr(),
                &3,
                &get_int_edge(one_byte, c"length".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        412,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        get_bool_edge(one_byte, c"truncated".as_ptr()).base.base.base.base.base.has_value()
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        413,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"GetBoolEdge(one_byte, \"truncated\").has_value()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        get_int_edge(one_byte, c"hash".as_ptr()).base.base.base.base.base.has_value()
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        414,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"GetIntEdge(one_byte, \"hash\").has_value()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        get_bool_edge(one_byte, c"two_byte_representation".as_ptr())
                            .base
                            .base
                            .base
                            .base
                            .base
                            .has_value()
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        415,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"GetBoolEdge(one_byte, \"two_byte_representation\").has_value()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"two_byte".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const two_byte,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        417,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_optional::<i32, i32>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"GetIntEdge(two_byte, \"length\")".as_ptr(),
                &4,
                &get_int_edge(two_byte, c"length".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        418,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        get_int_edge(two_byte, c"hash".as_ptr()).base.base.base.base.base.has_value()
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        419,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"GetIntEdge(two_byte, \"hash\").has_value()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(*optional::<bool>::value_mut_3(&mut get_bool_edge(
                        two_byte,
                        c"two_byte_representation".as_ptr()
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        420,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"GetBoolEdge(two_byte, \"two_byte_representation\").value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"truncated".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const truncated,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        422,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_optional::<i32, i32>(
                &raw mut gtest_ar,
                c"600".as_ptr(),
                c"GetIntEdge(truncated, \"length\")".as_ptr(),
                &600,
                &get_int_edge(truncated, c"length".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        423,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(*optional::<bool>::value_mut_3(&mut get_bool_edge(
                        truncated,
                        c"truncated".as_ptr()
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        424,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"GetBoolEdge(truncated, \"truncated\").value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        let mut hash = get_int_edge(truncated, c"hash".as_ptr());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(hash.base.base.base.base.base.has_value()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        426,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"hash.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"static_cast<int>(truncated_str->EnsureHash())".as_ptr(),
                c"hash.value()".as_ptr(),
                &(Name::ensure_hash(truncated_str.arrow().arrow() as *mut Name) as i32),
                optional::<i32>::value_mut(&raw mut hash),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        427,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"512u".as_ptr(),
                c"strlen(truncated->name())".as_ptr(),
                &512,
                &rt::strlen(HeapEntry::name(truncated)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        428,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"cons".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const cons,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        430,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_optional::<i32, i32>(
                &raw mut gtest_ar,
                c"200".as_ptr(),
                c"GetIntEdge(cons, \"length\")".as_ptr(),
                &200,
                &get_int_edge(cons, c"length".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        431,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        get_int_edge(cons, c"hash".as_ptr()).base.base.base.base.base.has_value()
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        432,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"GetIntEdge(cons, \"hash\").has_value()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<HeapEntryType, HeapEntryType>(
                &raw mut gtest_ar,
                c"HeapEntry::kConsString".as_ptr(),
                c"cons->type()".as_ptr(),
                &HeapEntryType::ConsString,
                &HeapEntry::type_(cons),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        433,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(has_named_edge(cons, c"first".as_ptr())),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        434,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasNamedEdge(*cons, \"first\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(has_named_edge(cons, c"second".as_ptr())),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        435,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasNamedEdge(*cons, \"second\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"sliced".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const sliced,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        437,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_optional::<i32, i32>(
                &raw mut gtest_ar,
                c"15".as_ptr(),
                c"GetIntEdge(sliced, \"length\")".as_ptr(),
                &15,
                &get_int_edge(sliced, c"length".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        438,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        get_int_edge(sliced, c"hash".as_ptr()).base.base.base.base.base.has_value()
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        439,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"GetIntEdge(sliced, \"hash\").has_value()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<HeapEntryType, HeapEntryType>(
                &raw mut gtest_ar,
                c"HeapEntry::kSlicedString".as_ptr(),
                c"sliced->type()".as_ptr(),
                &HeapEntryType::SlicedString,
                &HeapEntry::type_(sliced),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        440,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(has_named_edge(sliced, c"parent".as_ptr())),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        441,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasNamedEdge(*sliced, \"parent\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static HEAP_SNAPSHOT_TEST_STRING_PROPERTIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_string_properties_test_test_info() {
    *HEAP_SNAPSHOT_TEST_STRING_PROPERTIES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotTestStringPropertiesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StringProperties".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_heap_snapshot_test(),
            SuiteApiResolver::<WithHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                359,
            ),
            SuiteApiResolver::<WithHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                359,
            ),
            UniquePtrHeapSnapshotTestStringPropertiesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotTestStringPropertiesTest>>(TestFactoryImplVtable::<HeapSnapshotTestStringPropertiesTest>::new_heap_snapshot_test_string_properties_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTestStringPropertiesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapSnapshot::construct(this as *mut WithHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_TEST_STRING_PROPERTIES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithHeapSnapshot::destroy(this as *mut WithHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestStringPropertiesTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTestStringPropertiesTest),
    pub delete: unsafe fn(*mut HeapSnapshotTestStringPropertiesTest),
    pub set_up: unsafe fn(*mut HeapSnapshotTestStringPropertiesTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotTestStringPropertiesTest),
    pub test_body: unsafe fn(*mut HeapSnapshotTestStringPropertiesTest),
    pub setup: unsafe fn(*mut HeapSnapshotTestStringPropertiesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_TEST_STRING_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTestStringPropertiesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTestStringPropertiesTestVtable {
        destroy: HeapSnapshotTestStringPropertiesTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotTestStringPropertiesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotTestStringPropertiesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestSlicedStringOffsetTest {
    pub base: WithHeapSnapshot,
}

impl HeapSnapshotTestSlicedStringOffsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !FlagValues::STRING_SLICES.to_bool() {
            return;
        }
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let parent = FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            c"abcdefghijklmnopqrstuvwxyz".as_ptr(),
            AllocationType::Young,
        );
        let sliced = Factory::new_proper_sub_string(factory, DirectHandle::<String>::from_handle(parent), 5, 20);
        let snapshot = WithHeapSnapshot::take_heap_snapshot(this as *mut WithHeapSnapshot);
        // The value of a sliced string can be reconstructed from its parent, offset
        // and length.
        let entry = get_entry_for_heap_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), snapshot, sliced.deref().base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        458,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<HeapEntryType, HeapEntryType>(
                &raw mut gtest_ar,
                c"HeapEntry::kSlicedString".as_ptr(),
                c"entry->type()".as_ptr(),
                &HeapEntryType::SlicedString,
                &HeapEntry::type_(entry),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        459,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(has_named_edge(entry, c"parent".as_ptr())),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        460,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasNamedEdge(*entry, \"parent\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_optional::<i32, i32>(
                &raw mut gtest_ar,
                c"5".as_ptr(),
                c"GetIntEdge(entry, \"offset\")".as_ptr(),
                &5,
                &get_int_edge(entry, c"offset".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        461,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_optional::<i32, i32>(
                &raw mut gtest_ar,
                c"15".as_ptr(),
                c"GetIntEdge(entry, \"length\")".as_ptr(),
                &15,
                &get_int_edge(entry, c"length".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        462,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_SNAPSHOT_TEST_SLICED_STRING_OFFSET_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_sliced_string_offset_test_test_info() {
    *HEAP_SNAPSHOT_TEST_SLICED_STRING_OFFSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotTestSlicedStringOffsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SlicedStringOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_heap_snapshot_test(),
            SuiteApiResolver::<WithHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                444,
            ),
            SuiteApiResolver::<WithHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                444,
            ),
            UniquePtrHeapSnapshotTestSlicedStringOffsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotTestSlicedStringOffsetTest>>(TestFactoryImplVtable::<HeapSnapshotTestSlicedStringOffsetTest>::new_heap_snapshot_test_sliced_string_offset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTestSlicedStringOffsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapSnapshot::construct(this as *mut WithHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_TEST_SLICED_STRING_OFFSET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithHeapSnapshot::destroy(this as *mut WithHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestSlicedStringOffsetTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTestSlicedStringOffsetTest),
    pub delete: unsafe fn(*mut HeapSnapshotTestSlicedStringOffsetTest),
    pub set_up: unsafe fn(*mut HeapSnapshotTestSlicedStringOffsetTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotTestSlicedStringOffsetTest),
    pub test_body: unsafe fn(*mut HeapSnapshotTestSlicedStringOffsetTest),
    pub setup: unsafe fn(*mut HeapSnapshotTestSlicedStringOffsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_TEST_SLICED_STRING_OFFSET_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTestSlicedStringOffsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTestSlicedStringOffsetTestVtable {
        destroy: HeapSnapshotTestSlicedStringOffsetTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotTestSlicedStringOffsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotTestSlicedStringOffsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestScriptNameTest {
    pub base: WithHeapSnapshot,
}

impl HeapSnapshotTestScriptNameTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let context = WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::v8_context(
            this as *const WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        // 1. Anonymous script
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"const anonymous_script_var = 1;".as_ptr(),
        );
        // 2. Named script
        let source = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"const named_script_var = 2;".as_ptr());
        let origin_url = WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::new_string(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"foo.js".as_ptr(),
        );
        let v8_script = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::compile_with_origin(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, source, origin_url, false);
        __ignore_type::assign::<MaybeLocal<v8_value::Value>>(
            IGNORE_STATIC.p(),
            &Script::run(Local::<Script>::arrow(&raw const v8_script), context),
        );
        // Extract the internal Script object for the named script.
        let fun = Utils::open_handle_script(Local::<Script>::deref(&raw const v8_script));
        let script_obj = TaggedObject::from_tagged_impl(
            SharedFunctionInfo::script(JSFunction::shared(fun.arrow().arrow()).arrow()).base,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_script(script_obj)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        482,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsScript(script_obj)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let script = cast::<TaggedObject, Tagged<script::Script>, script::Script, Object>(script_obj);
        let snapshot = WithHeapSnapshot::take_heap_snapshot(this as *mut WithHeapSnapshot);
        // Verify the named Script entry in the snapshot.
        let entry = get_entry_for_heap_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), snapshot, script.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        489,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<HeapEntryType, HeapEntryType>(
                &raw mut gtest_ar,
                c"HeapEntry::kCode".as_ptr(),
                c"entry->type()".as_ptr(),
                &HeapEntryType::Code,
                &HeapEntry::type_(entry),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        490,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_streq(
                &raw mut gtest_ar,
                c"\"system / Script / foo.js\"".as_ptr(),
                c"entry->name()".as_ptr(),
                c"system / Script / foo.js".as_ptr(),
                HeapEntry::name(entry),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        491,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Verify that at least one anonymous Script entry exists.
        let anonymous_entry = get_entry_by_name(
            snapshot,
            c"system / Script".as_ptr(),
            optional::<HeapEntryType>::from_nullopt_t_heap_entry_type(NULLOPT),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"anonymous_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const anonymous_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        496,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<HeapEntryType, HeapEntryType>(
                &raw mut gtest_ar,
                c"HeapEntry::kCode".as_ptr(),
                c"anonymous_entry->type()".as_ptr(),
                &HeapEntryType::Code,
                &HeapEntry::type_(anonymous_entry),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        497,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_SNAPSHOT_TEST_SCRIPT_NAME_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_script_name_test_test_info() {
    *HEAP_SNAPSHOT_TEST_SCRIPT_NAME_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotTestScriptNameTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ScriptName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_heap_snapshot_test(),
            SuiteApiResolver::<WithHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                465,
            ),
            SuiteApiResolver::<WithHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                465,
            ),
            UniquePtrHeapSnapshotTestScriptNameTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotTestScriptNameTest>>(
                    TestFactoryImplVtable::<HeapSnapshotTestScriptNameTest>::new_heap_snapshot_test_script_name_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTestScriptNameTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapSnapshot::construct(this as *mut WithHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_TEST_SCRIPT_NAME_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithHeapSnapshot::destroy(this as *mut WithHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestScriptNameTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTestScriptNameTest),
    pub delete: unsafe fn(*mut HeapSnapshotTestScriptNameTest),
    pub set_up: unsafe fn(*mut HeapSnapshotTestScriptNameTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotTestScriptNameTest),
    pub test_body: unsafe fn(*mut HeapSnapshotTestScriptNameTest),
    pub setup: unsafe fn(*mut HeapSnapshotTestScriptNameTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_TEST_SCRIPT_NAME_TEST_VTABLE: rt::Const<(rt::VTable<HeapSnapshotTestScriptNameTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapSnapshotTestScriptNameTestVtable {
            destroy: HeapSnapshotTestScriptNameTest::destroy,
            delete: |p0| unsafe {
                HeapSnapshotTestScriptNameTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HeapSnapshotTestScriptNameTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestLongScriptNameTest {
    pub base: WithHeapSnapshot,
}

impl HeapSnapshotTestLongScriptNameTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let context = WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::v8_context(
            this as *const WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        // Set string limit to unlimited to allow very long names.
        FlagValue::<u32>::set(&raw mut (*V8_FLAGS.p()).heap_snapshot_string_limit, 0);
        // Re-initialize StringsStorage to pick up the new flag value.
        HeapProfiler::delete_all_snapshots(Heap::heap_profiler(Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ))));
        // Create a 5000-character script name.
        rt::object!(
            basic_string<i8>,
            long_name_str = <basic_string<i8>>::construct_with_n(5000, b'a' as i8, rt::zeroed!(allocator<i8>))
        );
        let source = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"const long_script_var = 3;".as_ptr());
        let origin_url = WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::new_string(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            <basic_string<i8>>::c_str(long_name_str),
        );
        let v8_script = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::compile_with_origin(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, source, origin_url, false);
        __ignore_type::assign::<MaybeLocal<v8_value::Value>>(
            IGNORE_STATIC.p(),
            &Script::run(Local::<Script>::arrow(&raw const v8_script), context),
        );
        // Extract the internal Script object.
        let fun = Utils::open_handle_script(Local::<Script>::deref(&raw const v8_script));
        let script_obj = TaggedObject::from_tagged_impl(
            SharedFunctionInfo::script(JSFunction::shared(fun.arrow().arrow()).arrow()).base,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_script(script_obj)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        520,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsScript(script_obj)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let script = cast::<TaggedObject, Tagged<script::Script>, script::Script, Object>(script_obj);
        let snapshot = WithHeapSnapshot::take_heap_snapshot(this as *mut WithHeapSnapshot);
        // Verify the Script entry in the snapshot.
        let entry = get_entry_for_heap_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), snapshot, script.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        527,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<HeapEntryType, HeapEntryType>(
                &raw mut gtest_ar,
                c"HeapEntry::kCode".as_ptr(),
                c"entry->type()".as_ptr(),
                &HeapEntryType::Code,
                &HeapEntry::type_(entry),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        528,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        // The name should start with the prefix, but be truncated to 4095 characters.
        rt::object!(
            basic_string<i8>,
            expected_prefix =
                <basic_string<i8>>::construct_with_s(c"system / Script / ".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"strncmp(entry->name(), expected_prefix.c_str(), expected_prefix.length())".as_ptr(),
                &0,
                &strncmp(
                    HeapEntry::name(entry),
                    <basic_string<i8>>::c_str(expected_prefix),
                    <basic_string<i8>>::length(expected_prefix),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        533,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"4095u".as_ptr(),
                c"strlen(entry->name())".as_ptr(),
                &4095,
                &rt::strlen(HeapEntry::name(entry)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        534,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        // It should NOT be the raw format string.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_strne(
                &raw mut gtest_ar,
                c"\"%s / %s\"".as_ptr(),
                c"entry->name()".as_ptr(),
                c"%s / %s".as_ptr(),
                HeapEntry::name(entry),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        536,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
    }
}

pub static HEAP_SNAPSHOT_TEST_LONG_SCRIPT_NAME_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_long_script_name_test_test_info() {
    *HEAP_SNAPSHOT_TEST_LONG_SCRIPT_NAME_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotTestLongScriptNameTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LongScriptName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_heap_snapshot_test(),
            SuiteApiResolver::<WithHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                500,
            ),
            SuiteApiResolver::<WithHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                500,
            ),
            UniquePtrHeapSnapshotTestLongScriptNameTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotTestLongScriptNameTest>>(TestFactoryImplVtable::<HeapSnapshotTestLongScriptNameTest>::new_heap_snapshot_test_long_script_name_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTestLongScriptNameTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapSnapshot::construct(this as *mut WithHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_TEST_LONG_SCRIPT_NAME_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithHeapSnapshot::destroy(this as *mut WithHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestLongScriptNameTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTestLongScriptNameTest),
    pub delete: unsafe fn(*mut HeapSnapshotTestLongScriptNameTest),
    pub set_up: unsafe fn(*mut HeapSnapshotTestLongScriptNameTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotTestLongScriptNameTest),
    pub test_body: unsafe fn(*mut HeapSnapshotTestLongScriptNameTest),
    pub setup: unsafe fn(*mut HeapSnapshotTestLongScriptNameTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_TEST_LONG_SCRIPT_NAME_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTestLongScriptNameTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTestLongScriptNameTestVtable {
        destroy: HeapSnapshotTestLongScriptNameTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotTestLongScriptNameTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotTestLongScriptNameTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestEphemeronHashTableEdgesTest {
    pub base: WithHeapSnapshot,
}

impl HeapSnapshotTestEphemeronHashTableEdgesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let weak_map_val =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"const weak_map = new WeakMap(); weak_map".as_ptr(),
            );
        let key_val =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"const key = {name: 'my_key'}; key".as_ptr(),
            );
        let val_val =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"const val = {name: 'my_val'}; val".as_ptr(),
            );
        let weak_map =
            cast::<Handle<Object>, Handle<JSWeakMap>, JSWeakMap, Object>(Utils::open_handle_data(
                Local::<v8_value::Value>::deref(&raw const weak_map_val) as *const Data,
            ));
        let key =
            cast::<Handle<Object>, Handle<JSObject>, JSObject, Object>(Utils::open_handle_data(
                Local::<v8_value::Value>::deref(&raw const key_val) as *const Data,
            ));
        let val =
            cast::<Handle<Object>, Handle<JSObject>, JSObject, Object>(Utils::open_handle_data(
                Local::<v8_value::Value>::deref(&raw const val_val) as *const Data,
            ));
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"weak_map.set(key, val);".as_ptr(),
        );
        let snapshot = WithHeapSnapshot::take_heap_snapshot(this as *mut WithHeapSnapshot);
        let weak_map_entry = get_entry_for_heap_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), snapshot, weak_map.deref().base);
        let key_entry = get_entry_for_heap_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), snapshot, key.deref().base);
        let val_entry = get_entry_for_heap_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), snapshot, val.deref().base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"weak_map_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const weak_map_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        561,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"key_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const key_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        562,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"val_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const val_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        563,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // The WeakMap has 3 edges: map + proto + table.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"weak_map_entry->children_count()".as_ptr(),
                &3,
                &HeapEntry::children_count(weak_map_entry),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        566,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid_const::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"FindFirstEdgeTo(*weak_map_entry, *key_entry)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                find_first_edge_to(weak_map_entry, key_entry),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        567,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid_const::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"FindFirstEdgeTo(*weak_map_entry, *val_entry)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                find_first_edge_to(weak_map_entry, val_entry),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        568,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let table = cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(
            JSWeakCollection::table(weak_map.arrow().arrow() as *const JSWeakCollection),
        );
        let table_entry = get_entry_for_heap_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), snapshot, table.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"table_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const table_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        573,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // There should be exactly 2 edges: 1) the map and 2) the ephemeron edge from
        // table -> value.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"table_entry->children_count()".as_ptr(),
                &2,
                &HeapEntry::children_count(table_entry),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        577,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Verify that there are NO edges from table to key.
        let table_to_key_edge = find_first_edge_to(table_entry, key_entry);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid_const::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"table_to_key_edge".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                table_to_key_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        582,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut expected_name = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, basic_string<i8>);
            rt::temp!(t_10, basic_string<i8>);
            rt::temp!(t_11, basic_string<i8>);
            rt::temp!(t_12, basic_string<i8>);
            rt::temp!(t_13, basic_string<i8>);
            rt::temp!(t_14, basic_string<i8>);
            add_move_move(
                t_14.p(),
                {
                    add_move_str(
                        t_12.p(),
                        {
                            add_move_move(
                                t_11.p(),
                                {
                                    add_move_str(
                                        t_9.p(),
                                        {
                                            add_move_move(
                                                t_8.p(),
                                                {
                                                    add_move_str(
                                                        t_6.p(),
                                                        {
                                                            add_move_move(
                                                                t_5.p(),
                                                                {
                                                                    add_move_str(
                                                                        t_3.p(),
                                                                        {
                                                                            add_str_move(
                                                                                t_2.p(),
                                                                                c" / part of key (".as_ptr(),
                                                                                {
                                                                                    <basic_string<i8>>::construct_with_s(t.p(), HeapEntry::name(key_entry), rt::zeroed!(allocator<i8>));
                                                                                    t.live()
                                                                                },
                                                                            );
                                                                            t_2.live()
                                                                        },
                                                                        c" @".as_ptr(),
                                                                    );
                                                                    t_3.live()
                                                                },
                                                                {
                                                                    to_string_u32(t_4.p(), HeapEntry::id(key_entry));
                                                                    t_4.live()
                                                                },
                                                            );
                                                            t_5.live()
                                                        },
                                                        c") -> value (".as_ptr(),
                                                    );
                                                    t_6.live()
                                                },
                                                {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_7.p(),
                                                        HeapEntry::name(val_entry),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_7.live()
                                                },
                                            );
                                            t_8.live()
                                        },
                                        c" @".as_ptr(),
                                    );
                                    t_9.live()
                                },
                                {
                                    to_string_u32(t_10.p(), HeapEntry::id(val_entry));
                                    t_10.live()
                                },
                            );
                            t_11.live()
                        },
                        c") pair in WeakMap (table @".as_ptr(),
                    );
                    t_12.live()
                },
                {
                    to_string_u32(t_13.p(), HeapEntry::id(table_entry));
                    t_13.live()
                },
            );
            add_move_str(&raw mut expected_name, t_14.live(), c")".as_ptr());
        }
        let _expected_name = rt::guard(&raw mut expected_name);
        // Verify that the only edge from table to val is the ephemeron edge.
        let table_to_val_edge = find_first_edge_to(table_entry, val_entry);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"table_to_val_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const table_to_val_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        593,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<HeapGraphEdgeType, HeapGraphEdgeType>(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kInternal".as_ptr(),
                c"table_to_val_edge->type()".as_ptr(),
                &HeapGraphEdgeType::Internal,
                &HeapGraphEdge::type_(table_to_val_edge),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        594,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        basic_string_view::<i8, CharTraitsI8>::from_s(HeapGraphEdge::name(table_to_val_edge))
                            .ends_with(<basic_string<i8>>::to_string_view(&raw const expected_name))
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        596,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"std::string_view(table_to_val_edge->name()).ends_with(expected_name)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Verify that the edge from key to val is the ephemeron edge.
        let key_to_val_edge = find_first_edge_to(key_entry, val_entry);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"key_to_val_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const key_to_val_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        601,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<HeapGraphEdgeType, HeapGraphEdgeType>(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kInternal".as_ptr(),
                c"key_to_val_edge->type()".as_ptr(),
                &HeapGraphEdgeType::Internal,
                &HeapGraphEdge::type_(key_to_val_edge),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        602,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        basic_string_view::<i8, CharTraitsI8>::from_s(HeapGraphEdge::name(key_to_val_edge))
                            .ends_with(<basic_string<i8>>::to_string_view(&raw const expected_name))
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        604,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"std::string_view(key_to_val_edge->name()).ends_with(expected_name)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static HEAP_SNAPSHOT_TEST_EPHEMERON_HASH_TABLE_EDGES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_ephemeron_hash_table_edges_test_test_info() {
    *HEAP_SNAPSHOT_TEST_EPHEMERON_HASH_TABLE_EDGES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotTestEphemeronHashTableEdgesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EphemeronHashTableEdges".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_heap_snapshot_test(),
            SuiteApiResolver::<WithHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                539,
            ),
            SuiteApiResolver::<WithHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                539,
            ),
            UniquePtrHeapSnapshotTestEphemeronHashTableEdgesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotTestEphemeronHashTableEdgesTest>>(TestFactoryImplVtable::<HeapSnapshotTestEphemeronHashTableEdgesTest>::new_heap_snapshot_test_ephemeron_hash_table_edges_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTestEphemeronHashTableEdgesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapSnapshot::construct(this as *mut WithHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_TEST_EPHEMERON_HASH_TABLE_EDGES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithHeapSnapshot::destroy(this as *mut WithHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestEphemeronHashTableEdgesTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTestEphemeronHashTableEdgesTest),
    pub delete: unsafe fn(*mut HeapSnapshotTestEphemeronHashTableEdgesTest),
    pub set_up: unsafe fn(*mut HeapSnapshotTestEphemeronHashTableEdgesTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotTestEphemeronHashTableEdgesTest),
    pub test_body: unsafe fn(*mut HeapSnapshotTestEphemeronHashTableEdgesTest),
    pub setup: unsafe fn(*mut HeapSnapshotTestEphemeronHashTableEdgesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_TEST_EPHEMERON_HASH_TABLE_EDGES_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTestEphemeronHashTableEdgesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTestEphemeronHashTableEdgesTestVtable {
        destroy: HeapSnapshotTestEphemeronHashTableEdgesTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotTestEphemeronHashTableEdgesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotTestEphemeronHashTableEdgesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotSharedHeapTestClientIsolateSnapshotTest {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>,
}

impl HeapSnapshotSharedHeapTestClientIsolateSnapshotTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, false));
        let client_isolate = IsolateWrapper::isolate(isolate_wrapper);
        let i_client_isolate = client_isolate as *mut Isolate;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Isolate::is_shared_space_isolate(i_client_isolate)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        614,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_client_isolate->is_shared_space_isolate()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let _isolate_scope = rt::scoped(IsolateScope::new(client_isolate));
        let _handle_scope = rt::scoped(HandleScope::new(i_client_isolate));
        let context = Context::make(
            client_isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<v8_value::Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(i_client_isolate) as *mut FactoryBase<Factory>,
            10,
            AllocationType::SharedOld,
            AllocationHint::new(),
        );
        let heap_profiler = Heap::heap_profiler(Isolate::heap(i_client_isolate));
        let options = HeapSnapshotOptions::new();
        let snapshot = HeapProfiler::take_snapshot(heap_profiler, options);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid::<HeapSnapshot>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"snapshot".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const snapshot,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        627,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_usize_u32(
                &raw mut gtest_ar,
                c"snapshot->entries().size()".as_ptr(),
                c"0u".as_ptr(),
                &deque::<HeapEntry>::size(HeapSnapshot::entries(snapshot)),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        628,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_SNAPSHOT_SHARED_HEAP_TEST_CLIENT_ISOLATE_SNAPSHOT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_shared_heap_test_client_isolate_snapshot_test_test_info() {
    *HEAP_SNAPSHOT_SHARED_HEAP_TEST_CLIENT_ISOLATE_SNAPSHOT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotSharedHeapTestClientIsolateSnapshotTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotSharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ClientIsolateSnapshot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestJSSharedMemoryWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                610,
            ),
            SuiteApiResolverTestJSSharedMemoryWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                610,
            ),
            UniquePtrHeapSnapshotSharedHeapTestClientIsolateSnapshotTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotSharedHeapTestClientIsolateSnapshotTest>>(TestFactoryImplVtable::<HeapSnapshotSharedHeapTestClientIsolateSnapshotTest>::new_heap_snapshot_shared_heap_test_client_isolate_snapshot_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotSharedHeapTestClientIsolateSnapshotTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::construct(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_SHARED_HEAP_TEST_CLIENT_ISOLATE_SNAPSHOT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::destroy(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotSharedHeapTestClientIsolateSnapshotTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotSharedHeapTestClientIsolateSnapshotTest),
    pub delete: unsafe fn(*mut HeapSnapshotSharedHeapTestClientIsolateSnapshotTest),
    pub set_up: unsafe fn(*mut HeapSnapshotSharedHeapTestClientIsolateSnapshotTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotSharedHeapTestClientIsolateSnapshotTest),
    pub test_body: unsafe fn(*mut HeapSnapshotSharedHeapTestClientIsolateSnapshotTest),
    pub setup:
        unsafe fn(*mut HeapSnapshotSharedHeapTestClientIsolateSnapshotTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_SHARED_HEAP_TEST_CLIENT_ISOLATE_SNAPSHOT_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotSharedHeapTestClientIsolateSnapshotTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotSharedHeapTestClientIsolateSnapshotTestVtable {
        destroy: HeapSnapshotSharedHeapTestClientIsolateSnapshotTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotSharedHeapTestClientIsolateSnapshotTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotSharedHeapTestClientIsolateSnapshotTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotSharedHeapTestMainIsolateSnapshotTest {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>,
}

impl HeapSnapshotSharedHeapTestMainIsolateSnapshotTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Isolate::is_shared_space_isolate(
                        WithIsolateScopeMixinVtable::<WithIsolateMixinTestJSSharedMemoryWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        632,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_isolate()->is_shared_space_isolate()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestJSSharedMemoryWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
        )));
        let context = Context::make(
            WithIsolateMixinTestJSSharedMemoryWithPlatform::v8_isolate(
                this as *const WithIsolateMixinTestJSSharedMemoryWithPlatform,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<v8_value::Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(WithIsolateScopeMixinVtable::<WithIsolateMixinTestJSSharedMemoryWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
            )) as *mut FactoryBase<Factory>,
            10,
            AllocationType::SharedOld,
            AllocationHint::new(),
        );
        let heap_profiler = Heap::heap_profiler(Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestJSSharedMemoryWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
        )));
        let options = HeapSnapshotOptions::new();
        let snapshot = HeapProfiler::take_snapshot(heap_profiler, options);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid::<HeapSnapshot>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"snapshot".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const snapshot,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        644,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_usize_u32(
                &raw mut gtest_ar,
                c"snapshot->entries().size()".as_ptr(),
                c"0u".as_ptr(),
                &deque::<HeapEntry>::size(HeapSnapshot::entries(snapshot)),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        645,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_SNAPSHOT_SHARED_HEAP_TEST_MAIN_ISOLATE_SNAPSHOT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_shared_heap_test_main_isolate_snapshot_test_test_info() {
    *HEAP_SNAPSHOT_SHARED_HEAP_TEST_MAIN_ISOLATE_SNAPSHOT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotSharedHeapTestMainIsolateSnapshotTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotSharedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MainIsolateSnapshot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestJSSharedMemoryWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                631,
            ),
            SuiteApiResolverTestJSSharedMemoryWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                631,
            ),
            UniquePtrHeapSnapshotSharedHeapTestMainIsolateSnapshotTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotSharedHeapTestMainIsolateSnapshotTest>>(TestFactoryImplVtable::<HeapSnapshotSharedHeapTestMainIsolateSnapshotTest>::new_heap_snapshot_shared_heap_test_main_isolate_snapshot_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotSharedHeapTestMainIsolateSnapshotTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::construct(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_SHARED_HEAP_TEST_MAIN_ISOLATE_SNAPSHOT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::destroy(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotSharedHeapTestMainIsolateSnapshotTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotSharedHeapTestMainIsolateSnapshotTest),
    pub delete: unsafe fn(*mut HeapSnapshotSharedHeapTestMainIsolateSnapshotTest),
    pub set_up: unsafe fn(*mut HeapSnapshotSharedHeapTestMainIsolateSnapshotTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotSharedHeapTestMainIsolateSnapshotTest),
    pub test_body: unsafe fn(*mut HeapSnapshotSharedHeapTestMainIsolateSnapshotTest),
    pub setup: unsafe fn(*mut HeapSnapshotSharedHeapTestMainIsolateSnapshotTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_SHARED_HEAP_TEST_MAIN_ISOLATE_SNAPSHOT_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotSharedHeapTestMainIsolateSnapshotTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotSharedHeapTestMainIsolateSnapshotTestVtable {
        destroy: HeapSnapshotSharedHeapTestMainIsolateSnapshotTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotSharedHeapTestMainIsolateSnapshotTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotSharedHeapTestMainIsolateSnapshotTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestScriptMetadataTest {
    pub base: WithHeapSnapshot,
}

impl HeapSnapshotTestScriptMetadataTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _handle_scope = rt::scoped(v8_local_handle::HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        // Compile a script.
        let source = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var a = 1;".as_ptr());
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<v8_value::Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"test-script.js".as_ptr()
                )),
                0,
                0,
                false,
                -1,
                Local::<v8_value::Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            source,
            origin,
        ));
        MaybeLocal::<v8_value::Value>::to_local_checked(&mut Script::run(
            Local::<Script>::arrow(&raw const script),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        // Get internal Script object.
        let fun = cast::<DirectHandle<JSFunction>, DirectHandle<JSFunction>, JSFunction, JSFunction>(
            Utils::open_direct_handle_script(Local::<Script>::deref(&raw const script)),
        );
        let i_script = DirectHandle::<script::Script>::with_object(cast::<TaggedHeapObject, Tagged<script::Script>, script::Script, HeapObject>(SharedFunctionInfo::script(JSFunction::shared(fun.arrow().arrow().arrow()).arrow())), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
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
        let snapshot = WithHeapSnapshot::take_heap_snapshot(this as *mut WithHeapSnapshot);
        let script_entry = get_entry_for_heap_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), snapshot, i_script.deref().base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"script_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const script_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        684,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // Default state should be compiled.
        let mut compilation_state = get_int_edge(script_entry, c"compilation_state".as_ptr());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        compilation_state.base.base.base.base.base.has_value()
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        689,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"compilation_state.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"static_cast<int>(Script::CompilationState::kCompiled)".as_ptr(),
                c"compilation_state.value()".as_ptr(),
                &(ScriptCompilationState::Compiled as i32),
                optional::<i32>::value_mut(&raw mut compilation_state),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        691,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let state_name_edge = get_named_edge(script_entry, c"compilation_state_name".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"state_name_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const state_name_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        695,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<basic_string<i8>, *const i8>(
                    &raw mut gtest_ar,
                    c"std::string(\"compiled\")".as_ptr(),
                    c"state_name_edge->to()->name()".as_ptr(),
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"compiled".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    &HeapEntry::name(HeapGraphEdge::to(state_name_edge)),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        696,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Defaults should be false.
        for edge_name in rt::values_in(&raw const bool_edges) {
            let mut val = get_bool_edge(script_entry, edge_name);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(val.base.base.base.base.base.has_value()),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = Message::shl_i8_const(
                            Message::shl_i8_array::<17>(t.live(), rt::literal(b"Edge not found: \0")),
                            edge_name,
                        ) as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                                __size: 55,
                                _of: std::marker::PhantomData,
                            },
                            701,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"val.has_value()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(*optional::<bool>::value_mut(&raw mut val)),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = Message::shl_i8_const(
                            Message::shl_i8_array::<26>(t.live(), rt::literal(b"Edge is true by default: \0")),
                            edge_name,
                        ) as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                                __size: 55,
                                _of: std::marker::PhantomData,
                            },
                            702,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"val.value()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        // Set metadata flags.
        script::Script::set_compilation_state(i_script.arrow().arrow().arrow(), ScriptCompilationState::Initial);
        script::Script::set_is_repl_mode(i_script.arrow().arrow().arrow(), true);
        script::Script::set_break_on_entry(i_script.arrow().arrow().arrow(), true);
        script::Script::set_produce_compile_hints(i_script.arrow().arrow().arrow(), true);
        script::Script::set_deserialized(i_script.arrow().arrow().arrow(), true);
        script::Script::set_origin_options(
            i_script.arrow().arrow().arrow(),
            ScriptOriginOptions::with_is_shared_cross_origin(true, true, true, true),
        );
        // 2. Verify modified values (true, state is initial).
        let snapshot = WithHeapSnapshot::take_heap_snapshot(this as *mut WithHeapSnapshot);
        let script_entry = get_entry_for_heap_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), snapshot, i_script.deref().base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"script_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const script_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        721,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // Verify compilation_state is "initial"
        let mut compilation_state = get_int_edge(script_entry, c"compilation_state".as_ptr());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        compilation_state.base.base.base.base.base.has_value()
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        726,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"compilation_state.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"static_cast<int>(Script::CompilationState::kInitial)".as_ptr(),
                c"compilation_state.value()".as_ptr(),
                &(ScriptCompilationState::Initial as i32),
                optional::<i32>::value_mut(&raw mut compilation_state),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        728,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let state_name_edge = get_named_edge(script_entry, c"compilation_state_name".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"state_name_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const state_name_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        732,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<basic_string<i8>, *const i8>(
                    &raw mut gtest_ar,
                    c"std::string(\"initial\")".as_ptr(),
                    c"state_name_edge->to()->name()".as_ptr(),
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"initial".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    &HeapEntry::name(HeapGraphEdge::to(state_name_edge)),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        733,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Verify booleans are true.
        for edge_name in rt::values_in(&raw const bool_edges) {
            let mut val = get_bool_edge(script_entry, edge_name);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(val.base.base.base.base.base.has_value()),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = Message::shl_i8_const(
                            Message::shl_i8_array::<17>(t.live(), rt::literal(b"Edge not found: \0")),
                            edge_name,
                        ) as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                                __size: 55,
                                _of: std::marker::PhantomData,
                            },
                            738,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"val.has_value()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(*optional::<bool>::value_mut(&raw mut val)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = Message::shl_i8_const(
                            Message::shl_i8_array::<16>(t.live(), rt::literal(b"Edge is false: \0")),
                            edge_name,
                        ) as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                                __size: 55,
                                _of: std::marker::PhantomData,
                            },
                            739,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"val.value()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
    }
}

pub static HEAP_SNAPSHOT_TEST_SCRIPT_METADATA_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_script_metadata_test_test_info() {
    *HEAP_SNAPSHOT_TEST_SCRIPT_METADATA_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotTestScriptMetadataTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ScriptMetadata".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_heap_snapshot_test(),
            SuiteApiResolver::<WithHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                650,
            ),
            SuiteApiResolver::<WithHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                650,
            ),
            UniquePtrHeapSnapshotTestScriptMetadataTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotTestScriptMetadataTest>>(TestFactoryImplVtable::<HeapSnapshotTestScriptMetadataTest>::new_heap_snapshot_test_script_metadata_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTestScriptMetadataTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapSnapshot::construct(this as *mut WithHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_TEST_SCRIPT_METADATA_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithHeapSnapshot::destroy(this as *mut WithHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestScriptMetadataTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTestScriptMetadataTest),
    pub delete: unsafe fn(*mut HeapSnapshotTestScriptMetadataTest),
    pub set_up: unsafe fn(*mut HeapSnapshotTestScriptMetadataTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotTestScriptMetadataTest),
    pub test_body: unsafe fn(*mut HeapSnapshotTestScriptMetadataTest),
    pub setup: unsafe fn(*mut HeapSnapshotTestScriptMetadataTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_TEST_SCRIPT_METADATA_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTestScriptMetadataTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTestScriptMetadataTestVtable {
        destroy: HeapSnapshotTestScriptMetadataTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotTestScriptMetadataTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotTestScriptMetadataTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestInstructionStreamReferencesTest {
    pub base: WithHeapSnapshot,
}

impl HeapSnapshotTestInstructionStreamReferencesTest {
    pub unsafe fn test_body(this: *mut Self) {
        if (*V8_FLAGS.p()).jitless.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"function bar(x) { return x.a + 1; }\nfunction foo(obj) { return bar(obj) + 'constant_string'; }\nlet obj = {a: 1};\n%NeverOptimizeFunction(bar);\n%PrepareFunctionForOptimization(foo);\nbar(obj);\nfoo(obj);\n%OptimizeFunctionOnNextCall(foo);\nfoo(obj);\n".as_ptr());
        let snapshot = WithHeapSnapshot::take_heap_snapshot(this as *mut WithHeapSnapshot);
        let foo_entry =
            get_entry_by_name(snapshot, c"foo".as_ptr(), optional::<HeapEntryType>::from_v(HeapEntryType::Closure));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"foo_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const foo_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        762,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let code_edge = get_named_edge(foo_entry, c"code".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"code_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const code_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        765,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let code_entry = HeapGraphEdge::to(code_edge) as *const HeapEntry;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"code_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const code_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        767,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let istream_edge = get_named_edge(code_entry, c"instruction_stream".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"istream_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const istream_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        771,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let istream_entry = HeapGraphEdge::to(istream_edge) as *const HeapEntry;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"istream_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const istream_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        773,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let back_code_edge = get_named_edge(istream_entry, c"code".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"back_code_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const back_code_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        776,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const HeapEntry, *mut HeapEntry>(
                &raw mut gtest_ar,
                c"code_entry".as_ptr(),
                c"back_code_edge->to()".as_ptr(),
                &raw const code_entry,
                &HeapGraphEdge::to(back_code_edge),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        777,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let reloc_info_edge = get_named_edge(istream_entry, c"relocation_info".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"reloc_info_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const reloc_info_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        781,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<HeapGraphEdgeType, HeapGraphEdgeType>(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kInternal".as_ptr(),
                c"reloc_info_edge->type()".as_ptr(),
                &HeapGraphEdgeType::Internal,
                &HeapGraphEdge::type_(reloc_info_edge),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        782,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // foo has a weak edge to bar's InstructionStream.
        let bar_entry =
            get_entry_by_name(snapshot, c"bar".as_ptr(), optional::<HeapEntryType>::from_v(HeapEntryType::Closure));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"bar_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const bar_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        787,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let bar_code_edge = get_named_edge(bar_entry, c"code".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"bar_code_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const bar_code_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        790,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let bar_code_entry = HeapGraphEdge::to(bar_code_edge) as *const HeapEntry;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"bar_code_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const bar_code_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        792,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let call_edge = find_first_edge_to(istream_entry, bar_entry);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"call_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const call_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        795,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<HeapGraphEdgeType, HeapGraphEdgeType>(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kWeak".as_ptr(),
                c"call_edge->type()".as_ptr(),
                &HeapGraphEdgeType::Weak,
                &HeapGraphEdge::type_(call_edge),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        796,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // foo should also reference the string "constant_string".
        let string_entry = get_entry_by_name(
            snapshot,
            c"constant_string".as_ptr(),
            optional::<HeapEntryType>::from_nullopt_t_heap_entry_type(NULLOPT),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"string_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const string_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        800,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let string_edge = find_first_edge_to(istream_entry, string_entry);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"string_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const string_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        804,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<HeapGraphEdgeType, HeapGraphEdgeType>(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kHidden".as_ptr(),
                c"string_edge->type()".as_ptr(),
                &HeapGraphEdgeType::Hidden,
                &HeapGraphEdge::type_(string_edge),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        805,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut hidden_edge_count: i32 = 0;
        let mut weak_edge_count: i32 = 0;
        let mut i: i32 = 0;
        while i < HeapEntry::children_count(istream_entry) {
            let edge = HeapEntry::child_const(istream_entry, i);
            // extract_instruction_stream_references emits RelocInfo edges as either weak
            // or hidden. The code and relocation_info fields are emitted as internal
            // edges.
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            matches!(HeapGraphEdge::type_(edge), HeapGraphEdgeType::Internal)
                                || matches!(HeapGraphEdge::type_(edge), HeapGraphEdgeType::Hidden)
                                || matches!(HeapGraphEdge::type_(edge), HeapGraphEdgeType::Weak)
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                                __size: 55,
                                _of: std::marker::PhantomData,
                            },
                            816,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"edge->type() == HeapGraphEdge::kInternal || edge->type() == HeapGraphEdge::kHidden || edge->type() == HeapGraphEdge::kWeak".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            if matches!(HeapGraphEdge::type_(edge), HeapGraphEdgeType::Hidden) {
                hidden_edge_count = hidden_edge_count.wrapping_add(1);
            } else if matches!(HeapGraphEdge::type_(edge), HeapGraphEdgeType::Weak) {
                weak_edge_count = weak_edge_count.wrapping_add(1);
            }
            i += 1;
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_i32(
                &raw mut gtest_ar,
                c"hidden_edge_count".as_ptr(),
                c"0".as_ptr(),
                &raw const hidden_edge_count,
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        823,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_i32(
                &raw mut gtest_ar,
                c"weak_edge_count".as_ptr(),
                c"0".as_ptr(),
                &raw const weak_edge_count,
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        824,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_SNAPSHOT_TEST_INSTRUCTION_STREAM_REFERENCES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_instruction_stream_references_test_test_info() {
    *HEAP_SNAPSHOT_TEST_INSTRUCTION_STREAM_REFERENCES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotTestInstructionStreamReferencesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InstructionStreamReferences".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_heap_snapshot_test(),
            SuiteApiResolver::<WithHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                744,
            ),
            SuiteApiResolver::<WithHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                744,
            ),
            UniquePtrHeapSnapshotTestInstructionStreamReferencesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotTestInstructionStreamReferencesTest>>(TestFactoryImplVtable::<HeapSnapshotTestInstructionStreamReferencesTest>::new_heap_snapshot_test_instruction_stream_references_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTestInstructionStreamReferencesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapSnapshot::construct(this as *mut WithHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_TEST_INSTRUCTION_STREAM_REFERENCES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithHeapSnapshot::destroy(this as *mut WithHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestInstructionStreamReferencesTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTestInstructionStreamReferencesTest),
    pub delete: unsafe fn(*mut HeapSnapshotTestInstructionStreamReferencesTest),
    pub set_up: unsafe fn(*mut HeapSnapshotTestInstructionStreamReferencesTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotTestInstructionStreamReferencesTest),
    pub test_body: unsafe fn(*mut HeapSnapshotTestInstructionStreamReferencesTest),
    pub setup: unsafe fn(*mut HeapSnapshotTestInstructionStreamReferencesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_TEST_INSTRUCTION_STREAM_REFERENCES_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTestInstructionStreamReferencesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTestInstructionStreamReferencesTestVtable {
        destroy: HeapSnapshotTestInstructionStreamReferencesTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotTestInstructionStreamReferencesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotTestInstructionStreamReferencesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn get_closure_context(snapshot: *mut HeapSnapshot, name: *const i8) -> *const HeapEntry {
    let closure = get_entry_by_name(snapshot, name, optional::<HeapEntryType>::from_v(HeapEntryType::Closure));
    if closure.is_null() {
        return std::ptr::null::<HeapEntry>();
    }
    let context_edge = get_named_edge(closure, c"context".as_ptr());
    if context_edge.is_null() {
        return std::ptr::null::<HeapEntry>();
    }
    HeapGraphEdge::to(context_edge)
}

pub unsafe fn assert_context_type(
    context_entry: *const HeapEntry,
    expected_instance_type: InstanceType,
    expected_instance_type_name: *const i8,
    expected_scope_type: ScopeType,
    expected_scope_type_name: *const i8,
) {
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_ne::<HeapEntry>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"context_entry".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &raw const context_entry,
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::FatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                    841,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
    }
    let map_edge = get_named_edge(context_entry, c"map".as_ptr());
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_ne::<HeapGraphEdge>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"map_edge".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &raw const map_edge,
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::FatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                    844,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
    }
    let map_entry = HeapGraphEdge::to(map_edge) as *const HeapEntry;
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_optional::<i32, i32>(
            &raw mut gtest_ar,
            c"static_cast<int>(expected_instance_type)".as_ptr(),
            c"GetIntEdge(map_entry, \"instance_type\")".as_ptr(),
            &(expected_instance_type as i32),
            &get_int_edge(map_entry, c"instance_type".as_ptr()),
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                    847,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    let instance_type_name_edge = get_named_edge(map_entry, c"instance_type_name".as_ptr());
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_ne::<HeapGraphEdge>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"instance_type_name_edge".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &raw const instance_type_name_edge,
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::FatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                    850,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_streq(
            &raw mut gtest_ar,
            c"expected_instance_type_name".as_ptr(),
            c"instance_type_name_edge->to()->name()".as_ptr(),
            expected_instance_type_name,
            HeapEntry::name(HeapGraphEdge::to(instance_type_name_edge)),
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                    852,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    let scope_info_edge = get_named_edge(context_entry, c"scope_info".as_ptr());
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_ne::<HeapGraphEdge>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"scope_info_edge".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &raw const scope_info_edge,
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::FatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                    856,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
    }
    let scope_info_entry = HeapGraphEdge::to(scope_info_edge) as *const HeapEntry;
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_optional::<i32, i32>(
            &raw mut gtest_ar,
            c"static_cast<int>(expected_scope_type)".as_ptr(),
            c"GetIntEdge(scope_info_entry, \"scope_type\")".as_ptr(),
            &(expected_scope_type as i32),
            &get_int_edge(scope_info_entry, c"scope_type".as_ptr()),
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                    859,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    let scope_type_name_edge = get_named_edge(scope_info_entry, c"scope_type_name".as_ptr());
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_ne::<HeapGraphEdge>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"scope_type_name_edge".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &raw const scope_type_name_edge,
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::FatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                    862,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_streq(
            &raw mut gtest_ar,
            c"expected_scope_type_name".as_ptr(),
            c"scope_type_name_edge->to()->name()".as_ptr(),
            expected_scope_type_name,
            HeapEntry::name(HeapGraphEdge::to(scope_type_name_edge)),
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                    863,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestFunctionContextVariablesTest {
    pub base: WithHeapSnapshot,
}

impl HeapSnapshotTestFunctionContextVariablesTest {
    pub unsafe fn test_body(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"function factory() {\n  let func_var = { name: 'function_scope_object' };\n  return function closure() { return func_var; };\n}\nglobalThis.f = factory();".as_ptr());
        let snapshot = WithHeapSnapshot::take_heap_snapshot(this as *mut WithHeapSnapshot);
        let func_context_entry = get_closure_context(snapshot, c"closure".as_ptr());
        assert_context_type(
            func_context_entry,
            instance_types::FUNCTION_CONTEXT_TYPE,
            c"FUNCTION_CONTEXT_TYPE".as_ptr(),
            ScopeType::FUNCTION_SCOPE,
            c"FUNCTION_SCOPE".as_ptr(),
        );
        let func_var_edge = get_named_edge(func_context_entry, c"func_var".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"func_var_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const func_var_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        881,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<HeapGraphEdgeType, HeapGraphEdgeType>(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kContextVariable".as_ptr(),
                c"func_var_edge->type()".as_ptr(),
                &HeapGraphEdgeType::ContextVariable,
                &HeapGraphEdge::type_(func_var_edge),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        882,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_SNAPSHOT_TEST_FUNCTION_CONTEXT_VARIABLES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_function_context_variables_test_test_info() {
    *HEAP_SNAPSHOT_TEST_FUNCTION_CONTEXT_VARIABLES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotTestFunctionContextVariablesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FunctionContextVariables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_heap_snapshot_test(),
            SuiteApiResolver::<WithHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                866,
            ),
            SuiteApiResolver::<WithHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                866,
            ),
            UniquePtrHeapSnapshotTestFunctionContextVariablesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotTestFunctionContextVariablesTest>>(TestFactoryImplVtable::<HeapSnapshotTestFunctionContextVariablesTest>::new_heap_snapshot_test_function_context_variables_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTestFunctionContextVariablesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapSnapshot::construct(this as *mut WithHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_TEST_FUNCTION_CONTEXT_VARIABLES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithHeapSnapshot::destroy(this as *mut WithHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestFunctionContextVariablesTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTestFunctionContextVariablesTest),
    pub delete: unsafe fn(*mut HeapSnapshotTestFunctionContextVariablesTest),
    pub set_up: unsafe fn(*mut HeapSnapshotTestFunctionContextVariablesTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotTestFunctionContextVariablesTest),
    pub test_body: unsafe fn(*mut HeapSnapshotTestFunctionContextVariablesTest),
    pub setup: unsafe fn(*mut HeapSnapshotTestFunctionContextVariablesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_TEST_FUNCTION_CONTEXT_VARIABLES_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTestFunctionContextVariablesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTestFunctionContextVariablesTestVtable {
        destroy: HeapSnapshotTestFunctionContextVariablesTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotTestFunctionContextVariablesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotTestFunctionContextVariablesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestBlockContextVariablesTest {
    pub base: WithHeapSnapshot,
}

impl HeapSnapshotTestBlockContextVariablesTest {
    pub unsafe fn test_body(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"function factory() {\n  {\n    let block_var = { name: 'block_scope_object' };\n    return function closure() { return block_var; };\n  }\n}\nglobalThis.f = factory();".as_ptr());
        let snapshot = WithHeapSnapshot::take_heap_snapshot(this as *mut WithHeapSnapshot);
        let block_context_entry = get_closure_context(snapshot, c"closure".as_ptr());
        assert_context_type(
            block_context_entry,
            instance_types::BLOCK_CONTEXT_TYPE,
            c"BLOCK_CONTEXT_TYPE".as_ptr(),
            ScopeType::BLOCK_SCOPE,
            c"BLOCK_SCOPE".as_ptr(),
        );
        let block_var_edge = get_named_edge(block_context_entry, c"block_var".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"block_var_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const block_var_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        902,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<HeapGraphEdgeType, HeapGraphEdgeType>(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kContextVariable".as_ptr(),
                c"block_var_edge->type()".as_ptr(),
                &HeapGraphEdgeType::ContextVariable,
                &HeapGraphEdge::type_(block_var_edge),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        903,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_SNAPSHOT_TEST_BLOCK_CONTEXT_VARIABLES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_block_context_variables_test_test_info() {
    *HEAP_SNAPSHOT_TEST_BLOCK_CONTEXT_VARIABLES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotTestBlockContextVariablesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BlockContextVariables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_heap_snapshot_test(),
            SuiteApiResolver::<WithHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                885,
            ),
            SuiteApiResolver::<WithHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                885,
            ),
            UniquePtrHeapSnapshotTestBlockContextVariablesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotTestBlockContextVariablesTest>>(TestFactoryImplVtable::<HeapSnapshotTestBlockContextVariablesTest>::new_heap_snapshot_test_block_context_variables_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTestBlockContextVariablesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapSnapshot::construct(this as *mut WithHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_TEST_BLOCK_CONTEXT_VARIABLES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithHeapSnapshot::destroy(this as *mut WithHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestBlockContextVariablesTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTestBlockContextVariablesTest),
    pub delete: unsafe fn(*mut HeapSnapshotTestBlockContextVariablesTest),
    pub set_up: unsafe fn(*mut HeapSnapshotTestBlockContextVariablesTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotTestBlockContextVariablesTest),
    pub test_body: unsafe fn(*mut HeapSnapshotTestBlockContextVariablesTest),
    pub setup: unsafe fn(*mut HeapSnapshotTestBlockContextVariablesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_TEST_BLOCK_CONTEXT_VARIABLES_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTestBlockContextVariablesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTestBlockContextVariablesTestVtable {
        destroy: HeapSnapshotTestBlockContextVariablesTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotTestBlockContextVariablesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotTestBlockContextVariablesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestCatchContextVariablesTest {
    pub base: WithHeapSnapshot,
}

impl HeapSnapshotTestCatchContextVariablesTest {
    pub unsafe fn test_body(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"function factory() {\n  try {\n    throw { name: 'catch_scope_object' };\n  } catch (catch_var) {\n    return function closure() { return catch_var; };\n  }\n}\nglobalThis.f = factory();".as_ptr());
        let snapshot = WithHeapSnapshot::take_heap_snapshot(this as *mut WithHeapSnapshot);
        let catch_context_entry = get_closure_context(snapshot, c"closure".as_ptr());
        assert_context_type(
            catch_context_entry,
            instance_types::CATCH_CONTEXT_TYPE,
            c"CATCH_CONTEXT_TYPE".as_ptr(),
            ScopeType::CATCH_SCOPE,
            c"CATCH_SCOPE".as_ptr(),
        );
        let catch_var_edge = get_named_edge(catch_context_entry, c"catch_var".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"catch_var_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const catch_var_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        924,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<HeapGraphEdgeType, HeapGraphEdgeType>(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kContextVariable".as_ptr(),
                c"catch_var_edge->type()".as_ptr(),
                &HeapGraphEdgeType::ContextVariable,
                &HeapGraphEdge::type_(catch_var_edge),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        925,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_SNAPSHOT_TEST_CATCH_CONTEXT_VARIABLES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_catch_context_variables_test_test_info() {
    *HEAP_SNAPSHOT_TEST_CATCH_CONTEXT_VARIABLES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotTestCatchContextVariablesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CatchContextVariables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_heap_snapshot_test(),
            SuiteApiResolver::<WithHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                906,
            ),
            SuiteApiResolver::<WithHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                906,
            ),
            UniquePtrHeapSnapshotTestCatchContextVariablesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotTestCatchContextVariablesTest>>(TestFactoryImplVtable::<HeapSnapshotTestCatchContextVariablesTest>::new_heap_snapshot_test_catch_context_variables_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTestCatchContextVariablesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapSnapshot::construct(this as *mut WithHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_TEST_CATCH_CONTEXT_VARIABLES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithHeapSnapshot::destroy(this as *mut WithHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestCatchContextVariablesTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTestCatchContextVariablesTest),
    pub delete: unsafe fn(*mut HeapSnapshotTestCatchContextVariablesTest),
    pub set_up: unsafe fn(*mut HeapSnapshotTestCatchContextVariablesTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotTestCatchContextVariablesTest),
    pub test_body: unsafe fn(*mut HeapSnapshotTestCatchContextVariablesTest),
    pub setup: unsafe fn(*mut HeapSnapshotTestCatchContextVariablesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_TEST_CATCH_CONTEXT_VARIABLES_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTestCatchContextVariablesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTestCatchContextVariablesTestVtable {
        destroy: HeapSnapshotTestCatchContextVariablesTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotTestCatchContextVariablesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotTestCatchContextVariablesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestSloppyEvalContextVariablesTest {
    pub base: WithHeapSnapshot,
}

impl HeapSnapshotTestSloppyEvalContextVariablesTest {
    pub unsafe fn test_body(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"function factory() {\n  return eval('let eval_var = { name: \"eval_scope_object\" }; function closure() { return eval_var; }; closure;');\n}\nglobalThis.f = factory();".as_ptr());
        let snapshot = WithHeapSnapshot::take_heap_snapshot(this as *mut WithHeapSnapshot);
        let eval_context_entry = get_closure_context(snapshot, c"closure".as_ptr());
        assert_context_type(
            eval_context_entry,
            instance_types::EVAL_CONTEXT_TYPE,
            c"EVAL_CONTEXT_TYPE".as_ptr(),
            ScopeType::EVAL_SCOPE,
            c"EVAL_SCOPE".as_ptr(),
        );
        let eval_var_edge = get_named_edge(eval_context_entry, c"eval_var".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"eval_var_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const eval_var_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        943,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<HeapGraphEdgeType, HeapGraphEdgeType>(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kContextVariable".as_ptr(),
                c"eval_var_edge->type()".as_ptr(),
                &HeapGraphEdgeType::ContextVariable,
                &HeapGraphEdge::type_(eval_var_edge),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        944,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_SNAPSHOT_TEST_SLOPPY_EVAL_CONTEXT_VARIABLES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_sloppy_eval_context_variables_test_test_info() {
    *HEAP_SNAPSHOT_TEST_SLOPPY_EVAL_CONTEXT_VARIABLES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotTestSloppyEvalContextVariablesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SloppyEvalContextVariables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_heap_snapshot_test(),
            SuiteApiResolver::<WithHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                928,
            ),
            SuiteApiResolver::<WithHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                928,
            ),
            UniquePtrHeapSnapshotTestSloppyEvalContextVariablesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotTestSloppyEvalContextVariablesTest>>(TestFactoryImplVtable::<HeapSnapshotTestSloppyEvalContextVariablesTest>::new_heap_snapshot_test_sloppy_eval_context_variables_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTestSloppyEvalContextVariablesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapSnapshot::construct(this as *mut WithHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_TEST_SLOPPY_EVAL_CONTEXT_VARIABLES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithHeapSnapshot::destroy(this as *mut WithHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestSloppyEvalContextVariablesTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTestSloppyEvalContextVariablesTest),
    pub delete: unsafe fn(*mut HeapSnapshotTestSloppyEvalContextVariablesTest),
    pub set_up: unsafe fn(*mut HeapSnapshotTestSloppyEvalContextVariablesTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotTestSloppyEvalContextVariablesTest),
    pub test_body: unsafe fn(*mut HeapSnapshotTestSloppyEvalContextVariablesTest),
    pub setup: unsafe fn(*mut HeapSnapshotTestSloppyEvalContextVariablesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_TEST_SLOPPY_EVAL_CONTEXT_VARIABLES_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTestSloppyEvalContextVariablesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTestSloppyEvalContextVariablesTestVtable {
        destroy: HeapSnapshotTestSloppyEvalContextVariablesTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotTestSloppyEvalContextVariablesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotTestSloppyEvalContextVariablesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestForOfLoopBlockContextVariablesTest {
    pub base: WithHeapSnapshot,
}

impl HeapSnapshotTestForOfLoopBlockContextVariablesTest {
    pub unsafe fn test_body(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"function factory() {\n  const closures = [];\n  for (let item of [{ name: 'item_1' }, { name: 'item_2' }]) {\n    closures.push(function closure() { return item; });\n  }\n  return closures;\n}\nglobalThis.closures = factory();".as_ptr());
        let snapshot = WithHeapSnapshot::take_heap_snapshot(this as *mut WithHeapSnapshot);
        let block_context_entry = get_closure_context(snapshot, c"closure".as_ptr());
        assert_context_type(
            block_context_entry,
            instance_types::BLOCK_CONTEXT_TYPE,
            c"BLOCK_CONTEXT_TYPE".as_ptr(),
            ScopeType::BLOCK_SCOPE,
            c"BLOCK_SCOPE".as_ptr(),
        );
        let item_var_edge = get_named_edge(block_context_entry, c"item".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"item_var_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const item_var_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        965,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<HeapGraphEdgeType, HeapGraphEdgeType>(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kContextVariable".as_ptr(),
                c"item_var_edge->type()".as_ptr(),
                &HeapGraphEdgeType::ContextVariable,
                &HeapGraphEdge::type_(item_var_edge),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        966,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_SNAPSHOT_TEST_FOR_OF_LOOP_BLOCK_CONTEXT_VARIABLES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_for_of_loop_block_context_variables_test_test_info() {
    *HEAP_SNAPSHOT_TEST_FOR_OF_LOOP_BLOCK_CONTEXT_VARIABLES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotTestForOfLoopBlockContextVariablesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ForOfLoopBlockContextVariables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_heap_snapshot_test(),
            SuiteApiResolver::<WithHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                947,
            ),
            SuiteApiResolver::<WithHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                947,
            ),
            UniquePtrHeapSnapshotTestForOfLoopBlockContextVariablesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotTestForOfLoopBlockContextVariablesTest>>(TestFactoryImplVtable::<HeapSnapshotTestForOfLoopBlockContextVariablesTest>::new_heap_snapshot_test_for_of_loop_block_context_variables_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTestForOfLoopBlockContextVariablesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapSnapshot::construct(this as *mut WithHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_TEST_FOR_OF_LOOP_BLOCK_CONTEXT_VARIABLES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithHeapSnapshot::destroy(this as *mut WithHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestForOfLoopBlockContextVariablesTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTestForOfLoopBlockContextVariablesTest),
    pub delete: unsafe fn(*mut HeapSnapshotTestForOfLoopBlockContextVariablesTest),
    pub set_up: unsafe fn(*mut HeapSnapshotTestForOfLoopBlockContextVariablesTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotTestForOfLoopBlockContextVariablesTest),
    pub test_body: unsafe fn(*mut HeapSnapshotTestForOfLoopBlockContextVariablesTest),
    pub setup: unsafe fn(*mut HeapSnapshotTestForOfLoopBlockContextVariablesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_TEST_FOR_OF_LOOP_BLOCK_CONTEXT_VARIABLES_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTestForOfLoopBlockContextVariablesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTestForOfLoopBlockContextVariablesTestVtable {
        destroy: HeapSnapshotTestForOfLoopBlockContextVariablesTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotTestForOfLoopBlockContextVariablesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotTestForOfLoopBlockContextVariablesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestNativeContextGlobalVariableTest {
    pub base: WithHeapSnapshot,
}

impl HeapSnapshotTestNativeContextGlobalVariableTest {
    pub unsafe fn test_body(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"var global_var = { name: 'global_var_object' };".as_ptr(),
        );
        let snapshot = WithHeapSnapshot::take_heap_snapshot(this as *mut WithHeapSnapshot);
        let native_context_entry = get_entry_by_name(
            snapshot,
            c"system / NativeContext".as_ptr(),
            optional::<HeapEntryType>::from_v(HeapEntryType::Native),
        );
        assert_context_type(
            native_context_entry,
            instance_types::NATIVE_CONTEXT_TYPE,
            c"NATIVE_CONTEXT_TYPE".as_ptr(),
            ScopeType::SCRIPT_SCOPE,
            c"SCRIPT_SCOPE".as_ptr(),
        );
        let global_obj_edge = get_named_edge(native_context_entry, c"global_object".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"global_obj_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const global_obj_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        980,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let global_obj_entry = HeapGraphEdge::to(global_obj_edge) as *const HeapEntry;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"global_obj_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const global_obj_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        982,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let global_var_edge = get_named_edge(global_obj_entry, c"global_var".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"global_var_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const global_var_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        986,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<HeapGraphEdgeType, HeapGraphEdgeType>(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kProperty".as_ptr(),
                c"global_var_edge->type()".as_ptr(),
                &HeapGraphEdgeType::Property,
                &HeapGraphEdge::type_(global_var_edge),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        987,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_SNAPSHOT_TEST_NATIVE_CONTEXT_GLOBAL_VARIABLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_native_context_global_variable_test_test_info() {
    *HEAP_SNAPSHOT_TEST_NATIVE_CONTEXT_GLOBAL_VARIABLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotTestNativeContextGlobalVariableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NativeContextGlobalVariable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_heap_snapshot_test(),
            SuiteApiResolver::<WithHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                969,
            ),
            SuiteApiResolver::<WithHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                969,
            ),
            UniquePtrHeapSnapshotTestNativeContextGlobalVariableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotTestNativeContextGlobalVariableTest>>(TestFactoryImplVtable::<HeapSnapshotTestNativeContextGlobalVariableTest>::new_heap_snapshot_test_native_context_global_variable_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTestNativeContextGlobalVariableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapSnapshot::construct(this as *mut WithHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_TEST_NATIVE_CONTEXT_GLOBAL_VARIABLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithHeapSnapshot::destroy(this as *mut WithHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestNativeContextGlobalVariableTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTestNativeContextGlobalVariableTest),
    pub delete: unsafe fn(*mut HeapSnapshotTestNativeContextGlobalVariableTest),
    pub set_up: unsafe fn(*mut HeapSnapshotTestNativeContextGlobalVariableTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotTestNativeContextGlobalVariableTest),
    pub test_body: unsafe fn(*mut HeapSnapshotTestNativeContextGlobalVariableTest),
    pub setup: unsafe fn(*mut HeapSnapshotTestNativeContextGlobalVariableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_TEST_NATIVE_CONTEXT_GLOBAL_VARIABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTestNativeContextGlobalVariableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTestNativeContextGlobalVariableTestVtable {
        destroy: HeapSnapshotTestNativeContextGlobalVariableTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotTestNativeContextGlobalVariableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotTestNativeContextGlobalVariableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestScriptContextVariablesTest {
    pub base: WithHeapSnapshot,
}

impl HeapSnapshotTestScriptContextVariablesTest {
    pub unsafe fn test_body(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"let script_let_var = { name: 'script_let_object' };\nconst script_const_var = { name: 'script_const_object' };\nglobalThis.closure = function closure() {\n  return [script_let_var, script_const_var];\n};".as_ptr());
        let snapshot = WithHeapSnapshot::take_heap_snapshot(this as *mut WithHeapSnapshot);
        let script_context_entry = get_closure_context(snapshot, c"closure".as_ptr());
        assert_context_type(
            script_context_entry,
            instance_types::SCRIPT_CONTEXT_TYPE,
            c"SCRIPT_CONTEXT_TYPE".as_ptr(),
            ScopeType::SCRIPT_SCOPE,
            c"SCRIPT_SCOPE".as_ptr(),
        );
        let let_var_edge = get_named_edge(script_context_entry, c"script_let_var".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"let_var_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const let_var_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1006,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<HeapGraphEdgeType, HeapGraphEdgeType>(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kContextVariable".as_ptr(),
                c"let_var_edge->type()".as_ptr(),
                &HeapGraphEdgeType::ContextVariable,
                &HeapGraphEdge::type_(let_var_edge),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1007,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let const_var_edge = get_named_edge(script_context_entry, c"script_const_var".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"const_var_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const const_var_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1011,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<HeapGraphEdgeType, HeapGraphEdgeType>(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kContextVariable".as_ptr(),
                c"const_var_edge->type()".as_ptr(),
                &HeapGraphEdgeType::ContextVariable,
                &HeapGraphEdge::type_(const_var_edge),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1012,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let previous_edge = get_named_edge(script_context_entry, c"previous".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"previous_edge".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const previous_edge,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1016,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let native_context_entry = HeapGraphEdge::to(previous_edge) as *const HeapEntry;
        assert_context_type(
            native_context_entry,
            instance_types::NATIVE_CONTEXT_TYPE,
            c"NATIVE_CONTEXT_TYPE".as_ptr(),
            ScopeType::SCRIPT_SCOPE,
            c"SCRIPT_SCOPE".as_ptr(),
        );
    }
}

pub static HEAP_SNAPSHOT_TEST_SCRIPT_CONTEXT_VARIABLES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_script_context_variables_test_test_info() {
    *HEAP_SNAPSHOT_TEST_SCRIPT_CONTEXT_VARIABLES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotTestScriptContextVariablesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ScriptContextVariables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_heap_snapshot_test(),
            SuiteApiResolver::<WithHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                990,
            ),
            SuiteApiResolver::<WithHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                990,
            ),
            UniquePtrHeapSnapshotTestScriptContextVariablesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotTestScriptContextVariablesTest>>(TestFactoryImplVtable::<HeapSnapshotTestScriptContextVariablesTest>::new_heap_snapshot_test_script_context_variables_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTestScriptContextVariablesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapSnapshot::construct(this as *mut WithHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_TEST_SCRIPT_CONTEXT_VARIABLES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithHeapSnapshot::destroy(this as *mut WithHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestScriptContextVariablesTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTestScriptContextVariablesTest),
    pub delete: unsafe fn(*mut HeapSnapshotTestScriptContextVariablesTest),
    pub set_up: unsafe fn(*mut HeapSnapshotTestScriptContextVariablesTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotTestScriptContextVariablesTest),
    pub test_body: unsafe fn(*mut HeapSnapshotTestScriptContextVariablesTest),
    pub setup: unsafe fn(*mut HeapSnapshotTestScriptContextVariablesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_TEST_SCRIPT_CONTEXT_VARIABLES_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTestScriptContextVariablesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTestScriptContextVariablesTestVtable {
        destroy: HeapSnapshotTestScriptContextVariablesTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotTestScriptContextVariablesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotTestScriptContextVariablesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestScriptSourceStringsUntruncatedTest {
    pub base: WithHeapSnapshot,
}

impl HeapSnapshotTestScriptSourceStringsUntruncatedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut script_source = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_str_move(t_2.p(), c"function very_long_function_name() { /* ".as_ptr(), {
                <basic_string<i8>>::construct_with_n(t.p(), 1500, b'x' as i8, rt::zeroed!(allocator<i8>));
                t.live()
            });
            add_move_str(&raw mut script_source, t_2.live(), c" */ return 42; }".as_ptr());
        }
        let _script_source = rt::guard(&raw mut script_source);
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            <basic_string<i8>>::c_str(&raw const script_source),
        );
        // Also test a dynamically constructed ConsString script source via eval.
        let mut eval_script_source = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_str_move(t_2.p(), c"function cons_script_func() { /* ".as_ptr(), {
                <basic_string<i8>>::construct_with_n(t.p(), 1500, b'z' as i8, rt::zeroed!(allocator<i8>));
                t.live()
            });
            add_move_str(&raw mut eval_script_source, t_2.live(), c" */ }".as_ptr());
        }
        let _eval_script_source = rt::guard(&raw mut eval_script_source);
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"eval('function cons_script_func() { /* ' + 'z'.repeat(1500) + ' */ }');".as_ptr(),
        );
        rt::object!(
            basic_string<i8>,
            regular_content = <basic_string<i8>>::construct_with_n(1500, b'y' as i8, rt::zeroed!(allocator<i8>))
        );
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move_str(
                t_2.p(),
                {
                    add_str(t.p(), c"globalThis.regular_long_string = '".as_ptr(), regular_content);
                    t.live()
                },
                c"';".as_ptr(),
            );
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                <basic_string<i8>>::c_str(t_2.live()),
            );
        }
        let snapshot = WithHeapSnapshot::take_heap_snapshot(this as *mut WithHeapSnapshot);
        let script_source_entry = get_entry_by_name(
            snapshot,
            <basic_string<i8>>::c_str(&raw const script_source),
            optional::<HeapEntryType>::from_v(HeapEntryType::String),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"script_source_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const script_source_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1042,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_streq(
                &raw mut gtest_ar,
                c"script_source.c_str()".as_ptr(),
                c"script_source_entry->name()".as_ptr(),
                <basic_string<i8>>::c_str(&raw const script_source),
                HeapEntry::name(script_source_entry),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1043,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Truncated flag should not be present on script source entry.
        let script_truncated = get_bool_edge(script_source_entry, c"truncated".as_ptr());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(script_truncated.base.base.base.base.base.has_value()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1048,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"script_truncated.has_value()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // ConsString script source should also not be truncated.
        let eval_source_entry = get_entry_by_name(
            snapshot,
            <basic_string<i8>>::c_str(&raw const eval_script_source),
            optional::<HeapEntryType>::from_v(HeapEntryType::String),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"eval_source_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const eval_source_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1053,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_streq(
                &raw mut gtest_ar,
                c"eval_script_source.c_str()".as_ptr(),
                c"eval_source_entry->name()".as_ptr(),
                <basic_string<i8>>::c_str(&raw const eval_script_source),
                HeapEntry::name(eval_source_entry),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1054,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let eval_script_truncated = get_bool_edge(eval_source_entry, c"truncated".as_ptr());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        eval_script_truncated.base.base.base.base.base.has_value()
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1057,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"eval_script_truncated.has_value()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Regular long string should be truncated to 1024 characters.
        let mut expected_truncated_regular = rt::room!(basic_string<i8>);
        <basic_string<i8>>::substr(&raw mut expected_truncated_regular, regular_content, 0, 1024);
        let _expected_truncated_regular = rt::guard(&raw mut expected_truncated_regular);
        let regular_string_entry = get_entry_by_name(
            snapshot,
            <basic_string<i8>>::c_str(&raw const expected_truncated_regular),
            optional::<HeapEntryType>::from_v(HeapEntryType::String),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"regular_string_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const regular_string_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1063,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let mut regular_truncated = get_bool_edge(regular_string_entry, c"truncated".as_ptr());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        regular_truncated.base.base.base.base.base.has_value()
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1067,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"regular_truncated.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(*optional::<bool>::value_mut(
                        &raw mut regular_truncated
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        1068,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"regular_truncated.value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static HEAP_SNAPSHOT_TEST_SCRIPT_SOURCE_STRINGS_UNTRUNCATED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_script_source_strings_untruncated_test_test_info() {
    *HEAP_SNAPSHOT_TEST_SCRIPT_SOURCE_STRINGS_UNTRUNCATED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotTestScriptSourceStringsUntruncatedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ScriptSourceStringsUntruncated".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_heap_snapshot_test(),
            SuiteApiResolver::<WithHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                1022,
            ),
            SuiteApiResolver::<WithHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                1022,
            ),
            UniquePtrHeapSnapshotTestScriptSourceStringsUntruncatedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotTestScriptSourceStringsUntruncatedTest>>(TestFactoryImplVtable::<HeapSnapshotTestScriptSourceStringsUntruncatedTest>::new_heap_snapshot_test_script_source_strings_untruncated_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTestScriptSourceStringsUntruncatedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapSnapshot::construct(this as *mut WithHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_TEST_SCRIPT_SOURCE_STRINGS_UNTRUNCATED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithHeapSnapshot::destroy(this as *mut WithHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestScriptSourceStringsUntruncatedTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTestScriptSourceStringsUntruncatedTest),
    pub delete: unsafe fn(*mut HeapSnapshotTestScriptSourceStringsUntruncatedTest),
    pub set_up: unsafe fn(*mut HeapSnapshotTestScriptSourceStringsUntruncatedTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotTestScriptSourceStringsUntruncatedTest),
    pub test_body: unsafe fn(*mut HeapSnapshotTestScriptSourceStringsUntruncatedTest),
    pub setup: unsafe fn(*mut HeapSnapshotTestScriptSourceStringsUntruncatedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_TEST_SCRIPT_SOURCE_STRINGS_UNTRUNCATED_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTestScriptSourceStringsUntruncatedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTestScriptSourceStringsUntruncatedTestVtable {
        destroy: HeapSnapshotTestScriptSourceStringsUntruncatedTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotTestScriptSourceStringsUntruncatedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotTestScriptSourceStringsUntruncatedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestWasmStructAndCustomMapReferencesTest {
    pub base: WithHeapSnapshot,
}

impl HeapSnapshotTestWasmStructAndCustomMapReferencesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            merged_descriptors = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_merged_descriptors, true)
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        rt::object!(module = WasmModule::construct());
        // Type 0: regular struct (described by Type 1) with an i32 and an externref.
        let mut struct_builder = StructTypeBaseBuilderImplStructTypeWasmModuleSignatureStorage::new_struct_type(
            &raw mut (*module).signature_storage,
            2,
            false,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        StructTypeBaseBuilderImplStructTypeWasmModuleSignatureStorage::add_field(
            &raw mut struct_builder,
            WASM_I32.to_value_type(),
            false,
            0,
        );
        StructTypeBaseBuilderImplStructTypeWasmModuleSignatureStorage::add_field(
            &raw mut struct_builder,
            WASM_EXTERN_REF.base.to_value_type(),
            false,
            0,
        );
        let struct_type = StructTypeBaseBuilderImplStructTypeWasmModuleSignatureStorage::build_struct_type(
            &raw mut struct_builder,
            ComputeOffsets::ComputeOffsets,
        ) as *const StructType;
        let mut struct_def = TypeDefinition::with_type(
            struct_type,
            NO_SUPER_TYPE,
            false,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        struct_def.descriptor = ModuleTypeIndex { base: TypeIndex { index: 1 } };
        WasmModule::add_type_for_testing(module, struct_def);
        // Type 1: descriptor struct (describes Type 0) with an i64 and an externref.
        let mut desc_builder = StructTypeBaseBuilderImplStructTypeWasmModuleSignatureStorage::new_struct_type(
            &raw mut (*module).signature_storage,
            2,
            true,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        StructTypeBaseBuilderImplStructTypeWasmModuleSignatureStorage::add_field(
            &raw mut desc_builder,
            WASM_I64.to_value_type(),
            false,
            0,
        );
        StructTypeBaseBuilderImplStructTypeWasmModuleSignatureStorage::add_field(
            &raw mut desc_builder,
            WASM_EXTERN_REF.base.to_value_type(),
            false,
            0,
        );
        let desc_type = StructTypeBaseBuilderImplStructTypeWasmModuleSignatureStorage::build_struct_type(
            &raw mut desc_builder,
            ComputeOffsets::ComputeOffsets,
        ) as *const StructType;
        let mut desc_def = TypeDefinition::with_type(
            desc_type,
            NO_SUPER_TYPE,
            false,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        desc_def.describes = ModuleTypeIndex { base: TypeIndex { index: 0 } };
        WasmModule::add_type_for_testing(module, desc_def);
        TypeCanonicalizer::add_recursive_group_wasm_module(get_type_canonicalizer(), module, 2);
        let struct_canon_index =
            WasmModule::canonical_type_id(module, ModuleTypeIndex { base: TypeIndex { index: 0 } });
        let desc_canon_index = WasmModule::canonical_type_id(module, ModuleTypeIndex { base: TypeIndex { index: 1 } });
        let struct_map = create_struct_map(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), struct_canon_index, DirectHandle::<Map>::new(), 0, DirectHandle::<NativeContext>::new());
        let desc_map = create_struct_map(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), desc_canon_index, DirectHandle::<Map>::new(), 0, DirectHandle::<NativeContext>::new());
        let struct_ref_target = Factory::new_js_object_with_null_proto(factory);
        let desc_ref_target = Factory::new_js_object_with_null_proto(factory);
        let custom_map = Factory::new_wasm_custom_map_uninitialized(
            factory,
            desc_type,
            struct_canon_index,
            WasmStruct::size(struct_type),
            instance_types::WASM_STRUCT_TYPE,
            struct_map,
            1,
            desc_map,
        );
        write_unaligned_value::<isize>(
            WasmCustomMap::raw_field_address(
                custom_map.arrow().arrow(),
                StructTypeBase::field_offset(desc_type as *const StructTypeBase, 0) as i32,
            ),
            9876543210,
        );
        let ref_offset = WasmCustomMap::HEADER_SIZE
            .wrapping_add(StructTypeBase::field_offset(desc_type as *const StructTypeBase, 1) as i32);
        <TaggedField<Object>>::store_i32::<TaggedObject>(
            custom_map.deref().base,
            ref_offset,
            TaggedObject::from_tagged_impl(desc_ref_target.deref().base.base),
        );
        WriteBarrier::for_value::<JSObject>(
            custom_map.deref().base,
            HeapObject::raw_maybe_weak_field(custom_map.arrow().arrow() as *const HeapObject, ref_offset),
            desc_ref_target.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let mut struct_fields = rt::room!([WasmValue; 2]);
        WasmValue::construct_from_i32(&raw mut struct_fields as *mut WasmValue, 42);
        WasmValue::construct_with_ref(
            (&raw mut struct_fields as *mut WasmValue).add(1),
            DirectHandle::<Object>::from_handle_js_object(struct_ref_target),
            CanonicalValueType { base: WASM_EXTERN_REF.base.base },
        );
        let wasm_struct = Factory::new_wasm_struct(
            factory,
            struct_type,
            &raw mut struct_fields as *mut WasmValue,
            DirectHandle::<Map>::from_handle_wasm_custom_map(custom_map),
        );
        let snapshot = WithHeapSnapshot::take_heap_snapshot(this as *mut WithHeapSnapshot);
        // Verify WasmStruct entry and its field edges.
        let struct_entry = get_entry_for_heap_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), snapshot, wasm_struct.deref().base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"struct_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const struct_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let struct_field0 = get_named_edge(struct_entry, c"$field0".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"struct_field0".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const struct_field0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<HeapGraphEdgeType, HeapGraphEdgeType>(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kInternal".as_ptr(),
                c"struct_field0->type()".as_ptr(),
                &HeapGraphEdgeType::Internal,
                &HeapGraphEdge::type_(struct_field0),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<HeapEntryType, HeapEntryType>(
                &raw mut gtest_ar,
                c"HeapEntry::kString".as_ptr(),
                c"struct_field0->to()->type()".as_ptr(),
                &HeapEntryType::String,
                &HeapEntry::type_(HeapGraphEdge::to(struct_field0)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_streq(
                &raw mut gtest_ar,
                c"\"42\"".as_ptr(),
                c"struct_field0->to()->name()".as_ptr(),
                c"42".as_ptr(),
                HeapEntry::name(HeapGraphEdge::to(struct_field0)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1148,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let struct_ref_entry = get_entry_for_heap_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), snapshot, struct_ref_target.deref().base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"struct_ref_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const struct_ref_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1152,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let struct_field1 = get_named_edge(struct_entry, c"$field1".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"struct_field1".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const struct_field1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<HeapGraphEdgeType, HeapGraphEdgeType>(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kProperty".as_ptr(),
                c"struct_field1->type()".as_ptr(),
                &HeapGraphEdgeType::Property,
                &HeapGraphEdge::type_(struct_field1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const HeapEntry, *mut HeapEntry>(
                &raw mut gtest_ar,
                c"struct_ref_entry".as_ptr(),
                c"struct_field1->to()".as_ptr(),
                &raw const struct_ref_entry,
                &HeapGraphEdge::to(struct_field1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Verify WasmCustomMap entry and its field edges.
        let custom_map_entry = get_entry_for_heap_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), snapshot, custom_map.deref().base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"custom_map_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const custom_map_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let desc_field0 = get_named_edge(custom_map_entry, c"$field0".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"desc_field0".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const desc_field0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<HeapGraphEdgeType, HeapGraphEdgeType>(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kInternal".as_ptr(),
                c"desc_field0->type()".as_ptr(),
                &HeapGraphEdgeType::Internal,
                &HeapGraphEdge::type_(desc_field0),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1165,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<HeapEntryType, HeapEntryType>(
                &raw mut gtest_ar,
                c"HeapEntry::kString".as_ptr(),
                c"desc_field0->to()->type()".as_ptr(),
                &HeapEntryType::String,
                &HeapEntry::type_(HeapGraphEdge::to(desc_field0)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_streq(
                &raw mut gtest_ar,
                c"\"9876543210\"".as_ptr(),
                c"desc_field0->to()->name()".as_ptr(),
                c"9876543210".as_ptr(),
                HeapEntry::name(HeapGraphEdge::to(desc_field0)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let desc_ref_entry = get_entry_for_heap_object(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), snapshot, desc_ref_target.deref().base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapEntry>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"desc_ref_entry".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const desc_ref_entry,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let desc_field1 = get_named_edge(custom_map_entry, c"$field1".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne::<HeapGraphEdge>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"desc_field1".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const desc_field1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<HeapGraphEdgeType, HeapGraphEdgeType>(
                &raw mut gtest_ar,
                c"HeapGraphEdge::kProperty".as_ptr(),
                c"desc_field1->type()".as_ptr(),
                &HeapGraphEdgeType::Property,
                &HeapGraphEdge::type_(desc_field1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1174,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const HeapEntry, *mut HeapEntry>(
                &raw mut gtest_ar,
                c"desc_ref_entry".as_ptr(),
                c"desc_field1->to()".as_ptr(),
                &raw const desc_ref_entry,
                &HeapGraphEdge::to(desc_field1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                        1175,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_SNAPSHOT_TEST_WASM_STRUCT_AND_CUSTOM_MAP_REFERENCES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_wasm_struct_and_custom_map_references_test_test_info() {
    *HEAP_SNAPSHOT_TEST_WASM_STRUCT_AND_CUSTOM_MAP_REFERENCES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapSnapshotTestWasmStructAndCustomMapReferencesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapSnapshotTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WasmStructAndCustomMapReferences".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_heap_snapshot_test(),
            SuiteApiResolver::<WithHeapSnapshot>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                1072,
            ),
            SuiteApiResolver::<WithHeapSnapshot>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".as_ptr(),
                1072,
            ),
            UniquePtrHeapSnapshotTestWasmStructAndCustomMapReferencesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapSnapshotTestWasmStructAndCustomMapReferencesTest>>(TestFactoryImplVtable::<HeapSnapshotTestWasmStructAndCustomMapReferencesTest>::new_heap_snapshot_test_wasm_struct_and_custom_map_references_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapSnapshotTestWasmStructAndCustomMapReferencesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapSnapshot::construct(this as *mut WithHeapSnapshot);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_SNAPSHOT_TEST_WASM_STRUCT_AND_CUSTOM_MAP_REFERENCES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithHeapSnapshot::destroy(this as *mut WithHeapSnapshot); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestWasmStructAndCustomMapReferencesTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTestWasmStructAndCustomMapReferencesTest),
    pub delete: unsafe fn(*mut HeapSnapshotTestWasmStructAndCustomMapReferencesTest),
    pub set_up: unsafe fn(*mut HeapSnapshotTestWasmStructAndCustomMapReferencesTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotTestWasmStructAndCustomMapReferencesTest),
    pub test_body: unsafe fn(*mut HeapSnapshotTestWasmStructAndCustomMapReferencesTest),
    pub setup:
        unsafe fn(*mut HeapSnapshotTestWasmStructAndCustomMapReferencesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_TEST_WASM_STRUCT_AND_CUSTOM_MAP_REFERENCES_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapSnapshotTestWasmStructAndCustomMapReferencesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTestWasmStructAndCustomMapReferencesTestVtable {
        destroy: HeapSnapshotTestWasmStructAndCustomMapReferencesTest::destroy,
        delete: |p0| unsafe {
            HeapSnapshotTestWasmStructAndCustomMapReferencesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapSnapshotTestWasmStructAndCustomMapReferencesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
