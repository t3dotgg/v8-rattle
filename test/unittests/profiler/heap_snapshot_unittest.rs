// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/profiler/heap-snapshot-unittest.cc

use std::ptr;
use crate::instance_types;
use crate::imports::{
    construct_10, construct_copy_value, construct_from_value_type, index, new_char_reader, size_2, strcmp, strncmp,
};
use crate::include::{v8_local_handle, v8_script};
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_isolate::IsolateScope;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_message::{ScriptOrigin, ScriptOriginOptions};
use crate::include::v8_profiler::{HeapSnapshotOptions, UNKNOWN_OBJECT_ID_STATIC};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::lib::deque::eq;
use crate::lib::json::reader::{CharReader, CharReaderBuilder, CharReaderVtable};
use crate::lib::json::value::{NULL_VALUE, Value};
use crate::lib::memory::{
    UniquePtrHeapSnapshotSharedHeapTestClientIsolateSnapshotTest,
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
    UniquePtrHeapSnapshotTestWasmStructAndCustomMapReferencesTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::optional::{NULLOPT, optional_2};
use crate::lib::string::{add_str, add_str_copy, add_string, add_string_string, string};
use crate::lib::string_view::string_view;
use crate::lib::tuple::IGNORE_STATIC;
use crate::lib::vector::vector;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check_eq, check_not_null, v8_fatal};
use crate::src::base::macros::arraysize;
use crate::src::base::memory::write_unaligned_value;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::vector::Vector;
use crate::src::common::globals::{AllocationHint, AllocationType, NewJSObjectType, ScopeType};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, HandleScope, Handle_2};
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::cast;
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_object::{HeapObject, is_script};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_collection::JSWeakMap;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::script::{Script, ScriptCompilationState};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::tagged_field::TaggedField;
use crate::src::objects::visitors::Root;
use crate::src::profiler::heap_snapshot_generator::{
    HeapEntry, HeapEntryType, HeapGraphEdge, HeapGraphEdgeType, HeapSnapshot,
};
use crate::src::wasm::canonical_types::get_type_canonicalizer;
use crate::src::wasm::struct_types::{BuilderImpl, ComputeOffsets, StructType};
use crate::src::wasm::value_type::{
    CanonicalValueType, ModuleTypeIndex, NO_SUPER_TYPE, TypeIndex, ValueType, WASM_EXTERN_REF, WASM_I32, WASM_I64,
};
use crate::src::wasm::wasm_module::{TypeDefinition, WasmModule, WasmModuleSignatureStorage};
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
    CountersMode, IsolateWrapper, TestJSSharedMemoryWithIsolate, TestJSSharedMemoryWithPlatform, TestWithContext,
    TestWithIsolate, TestWithPlatform, WithIsolateMixin, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_gt, assert_ne, assert_true,
    assert_true_2, expect_eq, expect_eq_2, expect_eq_6, expect_false, expect_gt, expect_streq, expect_streq_2,
    expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::FormatForComparisonStr;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    cmp_helper_strne, get_bool_assertion_failure_message, make_and_register_test_info,
};
use crate::third_party::libc__::src::src::string::to_string_u32;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTest {
    pub base: TestWithContext,
}

rt::derives!(HeapSnapshotTest, base: TestWithContext);

impl HeapSnapshotTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(HEAP_SNAPSHOT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }

    #[inline]
    pub unsafe fn take_heap_snapshot(&self) -> Ptr<HeapSnapshot> {
        let heap_profiler = TestWithIsolate::i_isolate(self).heap_mut().heap_profiler();
        let options = HeapSnapshotOptions::new();
        heap_profiler.take_snapshot(options)
    }

    #[inline]
    pub unsafe fn take_heap_snapshot_json(&self, ret: Ptr<Value>) {
        let heap_profiler = TestWithIsolate::i_isolate(self).heap_mut().heap_profiler();
        let options = HeapSnapshotOptions::new();
        rt::object!(string, raw_json = heap_profiler.take_snapshot_to_string(options));
        construct_from_value_type(ret.raw(), NULL_VALUE);
        let _root = rt::guard(ret);
        rt::local!(builder, CharReaderBuilder);
        construct_10(builder.raw());
        let _builder = rt::guard(builder);
        rt::scoped!(unique_ptr<CharReader, default_delete<CharReader>>, reader = unique_ptr::<CharReader, default_delete<CharReader>>::with_ptr(Ptr::new(new_char_reader(builder.raw()))));
        let object = reader.arrow();
        rt::check!(
            ((*object.cast::<Ptr<CharReaderVtable>>()).parse)(
                object.raw(),
                raw_json.c_str().raw(),
                raw_json.c_str().add(raw_json.size()).raw(),
                ret.raw(),
                ptr::null_mut()
            ),
            v8_fatal,
            c"reader->parse(raw_json.c_str(), raw_json.c_str() + raw_json.size(), &root, nullptr)"
        );
        core::mem::forget(_root);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTest),
    pub delete: unsafe fn(*mut HeapSnapshotTest),
    pub set_up: unsafe fn(*mut HeapSnapshotTest),
    pub tear_down: unsafe fn(*mut HeapSnapshotTest),
    pub test_body: unsafe fn(*mut HeapSnapshotTest),
    pub setup: unsafe fn(*mut HeapSnapshotTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_SNAPSHOT_TEST_VTABLE: rt::Const<(rt::VTable<HeapSnapshotTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HeapSnapshotTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestEmptyTest {
    pub base: HeapSnapshotTest,
}

rt::derives!(HeapSnapshotTestEmptyTest, base: HeapSnapshotTest);

impl HeapSnapshotTestEmptyTest {
    pub unsafe fn test_body(&self) {
        rt::object!(Value, mut root = self.take_heap_snapshot_json());
        rt::local!(meta, Value);
        construct_copy_value(meta.raw(), index(index(root.p().raw(), c"snapshot".as_ptr()), c"meta".as_ptr()));
        let _meta = rt::guard(meta);
        check_eq!(
            size_2(index(meta.raw(), c"node_fields".as_ptr())),
            size_2(index(meta.raw(), c"node_types".as_ptr())),
            c"meta[\"node_fields\"].size() == meta[\"node_types\"].size()"
        );
        check_eq!(
            size_2(index(meta.raw(), c"edge_fields".as_ptr())),
            size_2(index(meta.raw(), c"edge_types".as_ptr())),
            c"meta[\"edge_fields\"].size() == meta[\"edge_types\"].size()"
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Empty".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    55,
                ))
                .0,
            ),
            get_type_id_heap_snapshot_test(),
            SuiteApiResolver::<HeapSnapshotTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                55,
            ),
            SuiteApiResolver::<HeapSnapshotTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                55,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotTestEmptyTest>(
                    TestFactoryImpl::<HeapSnapshotTestEmptyTest>::new_heap_snapshot_test_empty_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl HeapSnapshotTestEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(HEAP_SNAPSHOT_TEST_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: HeapSnapshotTestEmptyTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestStringTableRootsAreWeakTest {
    pub base: HeapSnapshotTest,
}

rt::derives!(HeapSnapshotTestStringTableRootsAreWeakTest, base: HeapSnapshotTest);

impl HeapSnapshotTestStringTableRootsAreWeakTest {
    pub unsafe fn test_body(&self) {
        let snapshot = self.take_heap_snapshot();
        let string_table_entry = snapshot.gc_subroot(Root::StringTable);
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            string_table_entry.p(),
            HeapEntry,
            c"string_table_entry",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            67
        );
        assert_gt!(
            Ptr::to(&mut string_table_entry.children_count()),
            Ptr::to(&mut 0),
            c"string_table_entry->children_count()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            68
        );
        // All edges from the string table should be weak.
        let mut i: i32 = 0;
        while i < string_table_entry.children_count() {
            {
                let edge = string_table_entry.child(i);
                expect_eq_2!(
                    Ptr::to(&mut HeapGraphEdgeType::Weak),
                    Ptr::to(&mut edge.type_()),
                    HeapGraphEdgeType,
                    HeapGraphEdgeType,
                    c"HeapGraphEdge::kWeak",
                    c"edge->type()",
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
                    72
                );
            }
            i += 1;
        }
    }
}

pub static HEAP_SNAPSHOT_TEST_STRING_TABLE_ROOTS_ARE_WEAK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_string_table_roots_are_weak_test_test_info() {
    *HEAP_SNAPSHOT_TEST_STRING_TABLE_ROOTS_ARE_WEAK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"StringTableRootsAreWeak".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 63)).0), get_type_id_heap_snapshot_test(), SuiteApiResolver::<HeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 63), SuiteApiResolver::<HeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 63), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotTestStringTableRootsAreWeakTest>(TestFactoryImpl::<HeapSnapshotTestStringTableRootsAreWeakTest>::new_heap_snapshot_test_string_table_roots_are_weak_test())).0).release().cast())
    };
}

impl HeapSnapshotTestStringTableRootsAreWeakTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_TEST_STRING_TABLE_ROOTS_ARE_WEAK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotTestStringTableRootsAreWeakTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestPositionOnSharedFunctionInfoTest {
    pub base: HeapSnapshotTest,
}

rt::derives!(HeapSnapshotTestPositionOnSharedFunctionInfoTest, base: HeapSnapshotTest);

impl HeapSnapshotTestPositionOnSharedFunctionInfoTest {
    pub unsafe fn test_body(&self) {
        TestWithIsolate::run_js(self, c"globalThis.lazy = function lazy(x) { return x - 1; }\nglobalThis.compiled = function compiled(x) { ()=>x; return x + 1; }\ncompiled(1)".p());
        let snapshot = self.take_heap_snapshot();
        let mut compiled: Ptr<HeapEntry> = Ptr::null();
        let mut lazy: Ptr<HeapEntry> = Ptr::null();
        let range = snapshot.entries_mut();
        let begin = range.begin_mut::<12>();
        let end = range.end_mut::<12>();
        while !eq(begin, end) {
            let entry = begin.deref();
            if matches!(entry.type_(), HeapEntryType::Closure) {
                if strcmp(entry.name().raw(), c"compiled".as_ptr()) == 0 {
                    compiled = entry;
                } else if strcmp(entry.name().raw(), c"lazy".as_ptr()) == 0 {
                    lazy = entry;
                }
            }
            begin.inc::<12>();
        }
        check_not_null!(compiled, c"(compiled) != nullptr");
        check_not_null!(lazy, c"(lazy) != nullptr");
        // Find references to shared function info.
        let compiled_sfi_edge = get_named_edge(compiled, c"shared".p());
        check_not_null!(compiled_sfi_edge, c"(compiled_sfi_edge) != nullptr");
        let compiled_sfi = compiled_sfi_edge.to();
        let lazy_sfi_edge = get_named_edge(lazy, c"shared".p());
        check_not_null!(lazy_sfi_edge, c"(lazy_sfi_edge) != nullptr");
        let lazy_sfi = lazy_sfi_edge.to();
        // Check that start_position and end_position edges exist on compiled_sfi.
        let start_position = get_int_edge(compiled_sfi, c"start_position".p());
        expect_true!(
            start_position.has_value(),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"start_position.has_value()",
            111
        );
        expect_eq!(
            Ptr::to(&mut 92),
            start_position.value_mut(),
            i32,
            i32,
            c"92",
            c"start_position.value()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            112
        );
        let end_position = get_int_edge(compiled_sfi, c"end_position".p());
        expect_true!(
            end_position.has_value(),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"end_position.has_value()",
            115
        );
        expect_eq!(
            Ptr::to(&mut 120),
            end_position.value_mut(),
            i32,
            i32,
            c"120",
            c"end_position.value()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            116
        );
        let lazy_start_position = get_int_edge(lazy_sfi, c"start_position".p());
        expect_true!(
            lazy_start_position.has_value(),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"lazy_start_position.has_value()",
            120
        );
        expect_eq!(
            Ptr::to(&mut 31),
            lazy_start_position.value_mut(),
            i32,
            i32,
            c"31",
            c"lazy_start_position.value()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            121
        );
        let lazy_end_position = get_int_edge(lazy_sfi, c"end_position".p());
        expect_true!(
            lazy_end_position.has_value(),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"lazy_end_position.has_value()",
            124
        );
        expect_eq_2!(
            Ptr::to(&mut 52),
            lazy_end_position.value_mut(),
            i32,
            i32,
            c"52",
            c"lazy_end_position.value()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            125
        );
    }
}

pub static HEAP_SNAPSHOT_TEST_POSITION_ON_SHARED_FUNCTION_INFO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_position_on_shared_function_info_test_test_info() {
    *HEAP_SNAPSHOT_TEST_POSITION_ON_SHARED_FUNCTION_INFO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"PositionOnSharedFunctionInfo".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 78)).0), get_type_id_heap_snapshot_test(), SuiteApiResolver::<HeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 78), SuiteApiResolver::<HeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 78), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotTestPositionOnSharedFunctionInfoTest>(TestFactoryImpl::<HeapSnapshotTestPositionOnSharedFunctionInfoTest>::new_heap_snapshot_test_position_on_shared_function_info_test())).0).release().cast())
    };
}

impl HeapSnapshotTestPositionOnSharedFunctionInfoTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_TEST_POSITION_ON_SHARED_FUNCTION_INFO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotTestPositionOnSharedFunctionInfoTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestContextGroupingByScopeInfoTest {
    pub base: HeapSnapshotTest,
}

rt::derives!(HeapSnapshotTestContextGroupingByScopeInfoTest, base: HeapSnapshotTest);

impl HeapSnapshotTestContextGroupingByScopeInfoTest {
    pub unsafe fn test_body(&self) {
        TestWithIsolate::run_js(self, c"function factory() {\n  let x = 1;\n  return function closure() { return x; };\n}\nglobalThis.f1 = factory();\nglobalThis.f2 = factory();\n".p());
        let snapshot = self.take_heap_snapshot();
        let mut closure: Ptr<HeapEntry> = Ptr::null();
        let range = snapshot.entries_mut();
        let begin = range.begin_mut::<12>();
        let end = range.end_mut::<12>();
        while !eq(begin, end) {
            let entry = begin.deref();
            if matches!(entry.type_(), HeapEntryType::Closure) && strcmp(entry.name().raw(), c"closure".as_ptr()) == 0 {
                closure = entry;
                break;
            }
            begin.inc::<12>();
        }
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            closure.p(),
            HeapEntry,
            c"closure",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            146
        );
        let context_edge = get_named_edge(closure, c"context".p());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            context_edge.p(),
            HeapGraphEdge,
            c"context_edge",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            149
        );
        let context_entry = context_edge.to();
        let scope_info_edge = get_named_edge(context_entry, c"scope_info".p());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            scope_info_edge.p(),
            HeapGraphEdge,
            c"scope_info_edge",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            154
        );
        let scope_info_entry = scope_info_edge.to();
        rt::local!(expected_name, [i8; 100]);
        rt::snprintf(
            expected_name.cast::<i8>(),
            rt::len(expected_name),
            c"system / Context / scope @%u".p(),
            rt::va!(scope_info_entry.id()),
        );
        let mut count: i32 = 0;
        let range_2 = snapshot.entries_mut();
        let begin_2 = range_2.begin_mut::<12>();
        let end_2 = range_2.end_mut::<12>();
        while !eq(begin_2, end_2) {
            let entry = begin_2.deref();
            if strcmp(entry.name().raw(), expected_name.raw() as *const i8) == 0 {
                count = count.wrapping_add(1);
            }
            begin_2.inc::<12>();
        }
        expect_eq_2!(
            count.p(),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"count",
            c"2",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            167
        );
    }
}

pub static HEAP_SNAPSHOT_TEST_CONTEXT_GROUPING_BY_SCOPE_INFO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_context_grouping_by_scope_info_test_test_info() {
    *HEAP_SNAPSHOT_TEST_CONTEXT_GROUPING_BY_SCOPE_INFO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"ContextGroupingByScopeInfo".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 128)).0), get_type_id_heap_snapshot_test(), SuiteApiResolver::<HeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 128), SuiteApiResolver::<HeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 128), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotTestContextGroupingByScopeInfoTest>(TestFactoryImpl::<HeapSnapshotTestContextGroupingByScopeInfoTest>::new_heap_snapshot_test_context_grouping_by_scope_info_test())).0).release().cast())
    };
}

impl HeapSnapshotTestContextGroupingByScopeInfoTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_TEST_CONTEXT_GROUPING_BY_SCOPE_INFO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotTestContextGroupingByScopeInfoTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestScopeInfoPropertiesTest {
    pub base: HeapSnapshotTest,
}

rt::derives!(HeapSnapshotTestScopeInfoPropertiesTest, base: HeapSnapshotTest);

impl HeapSnapshotTestScopeInfoPropertiesTest {
    pub unsafe fn test_body(&self) {
        TestWithIsolate::run_js(self, c"globalThis.f = function f_func(a, b) {\n  let x = a + b;\n  globalThis.g = function g_func(p1) { return x + p1; };\n}\nf(1, 2);\ng(3);".p());
        let snapshot = self.take_heap_snapshot();
        let mut g_closure: Ptr<HeapEntry> = Ptr::null();
        let mut f_closure: Ptr<HeapEntry> = Ptr::null();
        let range = snapshot.entries_mut();
        let begin = range.begin_mut::<12>();
        let end = range.end_mut::<12>();
        while !eq(begin, end) {
            let entry = begin.deref();
            if matches!(entry.type_(), HeapEntryType::Closure) {
                if strcmp(entry.name().raw(), c"g_func".as_ptr()) == 0 {
                    g_closure = entry;
                } else if strcmp(entry.name().raw(), c"f_func".as_ptr()) == 0 {
                    f_closure = entry;
                }
            }
            begin.inc::<12>();
        }
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            g_closure.p(),
            HeapEntry,
            c"g_closure",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            191
        );
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            f_closure.p(),
            HeapEntry,
            c"f_closure",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            192
        );
        // Check g_func's ScopeInfo
        {
            let sfi_edge = get_named_edge(g_closure, c"shared".p());
            assert_ne!(
                Ptr::to(&mut Ptr::null()),
                sfi_edge.p(),
                HeapGraphEdge,
                c"sfi_edge",
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
                197
            );
            let sfi = sfi_edge.to();
            let scope_info_edge = get_named_edge(sfi, c"name_or_scope_info".p());
            assert_ne!(
                Ptr::to(&mut Ptr::null()),
                scope_info_edge.p(),
                HeapGraphEdge,
                c"scope_info_edge",
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
                202
            );
            let scope_info = scope_info_edge.to();
            let scope_type = get_int_edge(scope_info, c"scope_type".p());
            assert_true!(
                scope_type.has_value(),
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
                c"scope_type.has_value()",
                206
            );
            expect_eq!(
                Ptr::to(&mut ScopeType::FUNCTION_SCOPE),
                scope_type.value_mut(),
                ScopeType,
                i32,
                c"v8::internal::FUNCTION_SCOPE",
                c"scope_type.value()",
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
                207
            );
            let scope_type_name_edge = get_named_edge(scope_info, c"scope_type_name".p());
            assert_ne!(
                Ptr::to(&mut Ptr::null()),
                scope_type_name_edge.p(),
                HeapGraphEdge,
                c"scope_type_name_edge",
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
                211
            );
            expect_streq!(
                c"FUNCTION_SCOPE".p(),
                scope_type_name_edge.to().name(),
                c"\"FUNCTION_SCOPE\"",
                c"scope_type_name_edge->to()->name()",
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
                212
            );
            let scope_id = get_int_edge(scope_info, c"scope_id".p());
            assert_true!(
                scope_id.has_value(),
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
                c"scope_id.has_value()",
                215
            );
            // scope id is the start position of that scope. So needs to be updated when
            // the script changes.
            expect_eq!(
                Ptr::to(&mut 88),
                scope_id.value_mut(),
                i32,
                i32,
                c"88",
                c"scope_id.value()",
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
                218
            );
            let parameter_count = get_int_edge(scope_info, c"parameter_count".p());
            assert_true!(
                parameter_count.has_value(),
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
                c"parameter_count.has_value()",
                222
            );
            expect_eq!(
                Ptr::to(&mut 1),
                parameter_count.value_mut(),
                i32,
                i32,
                c"1",
                c"parameter_count.value()",
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
                223
            );
            let start_position = get_int_edge(scope_info, c"start_position".p());
            assert_true!(
                start_position.has_value(),
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
                c"start_position.has_value()",
                227
            );
            expect_eq!(
                Ptr::to(&mut 88),
                start_position.value_mut(),
                i32,
                i32,
                c"88",
                c"start_position.value()",
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
                228
            );
            let end_position = get_int_edge(scope_info, c"end_position".p());
            assert_true!(
                end_position.has_value(),
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
                c"end_position.has_value()",
                231
            );
            expect_eq!(
                Ptr::to(&mut 111),
                end_position.value_mut(),
                i32,
                i32,
                c"111",
                c"end_position.value()",
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
                232
            );
            let context_local_count = get_int_edge(scope_info, c"context_local_count".p());
            assert_true!(
                context_local_count.has_value(),
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
                c"context_local_count.has_value()",
                236
            );
            expect_eq!(
                Ptr::to(&mut 0),
                context_local_count.value_mut(),
                i32,
                i32,
                c"0",
                c"context_local_count.value()",
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
                237
            );
            // Check outer_scope_info points from g's ScopeInfo to f's ScopeInfo
            let f_sfi_edge = get_named_edge(f_closure, c"shared".p());
            assert_ne!(
                Ptr::to(&mut Ptr::null()),
                f_sfi_edge.p(),
                HeapGraphEdge,
                c"f_sfi_edge",
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
                241
            );
            let f_scope_info = get_named_edge(f_sfi_edge.to(), c"name_or_scope_info".p()).to();
            let outer_edge = get_named_edge(scope_info, c"outer_scope_info".p());
            assert_ne!(
                Ptr::to(&mut Ptr::null()),
                outer_edge.p(),
                HeapGraphEdge,
                c"outer_edge",
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
                247
            );
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<HeapEntry>, Ptr<HeapEntry>, ()>(c"f_scope_info".p(), c"outer_edge->to()".p(), f_scope_info.p(), Ptr::to(&mut outer_edge.to())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                        248,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Check f_func's ScopeInfo
        let sfi_edge = get_named_edge(f_closure, c"shared".p());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            sfi_edge.p(),
            HeapGraphEdge,
            c"sfi_edge",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            254
        );
        let sfi = sfi_edge.to();
        let scope_info_edge = get_named_edge(sfi, c"name_or_scope_info".p());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            scope_info_edge.p(),
            HeapGraphEdge,
            c"scope_info_edge",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            259
        );
        let scope_info = scope_info_edge.to();
        let scope_type = get_int_edge(scope_info, c"scope_type".p());
        assert_true!(
            scope_type.has_value(),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"scope_type.has_value()",
            263
        );
        expect_eq!(
            Ptr::to(&mut ScopeType::FUNCTION_SCOPE),
            scope_type.value_mut(),
            ScopeType,
            i32,
            c"v8::internal::FUNCTION_SCOPE",
            c"scope_type.value()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            264
        );
        let scope_type_name_edge = get_named_edge(scope_info, c"scope_type_name".p());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            scope_type_name_edge.p(),
            HeapGraphEdge,
            c"scope_type_name_edge",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            268
        );
        expect_streq!(
            c"FUNCTION_SCOPE".p(),
            scope_type_name_edge.to().name(),
            c"\"FUNCTION_SCOPE\"",
            c"scope_type_name_edge->to()->name()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            269
        );
        let scope_id = get_int_edge(scope_info, c"scope_id".p());
        assert_true!(
            scope_id.has_value(),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"scope_id.has_value()",
            272
        );
        // scope id is the start position of that scope. So needs to be updated when
        // the script changes.
        expect_eq!(
            Ptr::to(&mut 30),
            scope_id.value_mut(),
            i32,
            i32,
            c"30",
            c"scope_id.value()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            275
        );
        let parameter_count = get_int_edge(scope_info, c"parameter_count".p());
        assert_true!(
            parameter_count.has_value(),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"parameter_count.has_value()",
            279
        );
        expect_eq!(
            Ptr::to(&mut 2),
            parameter_count.value_mut(),
            i32,
            i32,
            c"2",
            c"parameter_count.value()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            280
        );
        let start_position = get_int_edge(scope_info, c"start_position".p());
        assert_true!(
            start_position.has_value(),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"start_position.has_value()",
            284
        );
        expect_eq!(
            Ptr::to(&mut 30),
            start_position.value_mut(),
            i32,
            i32,
            c"30",
            c"start_position.value()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            285
        );
        let end_position = get_int_edge(scope_info, c"end_position".p());
        assert_true!(
            end_position.has_value(),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"end_position.has_value()",
            288
        );
        expect_eq!(
            Ptr::to(&mut 114),
            end_position.value_mut(),
            i32,
            i32,
            c"114",
            c"end_position.value()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            289
        );
        let context_local_count = get_int_edge(scope_info, c"context_local_count".p());
        assert_true_2!(
            context_local_count.has_value(),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"context_local_count.has_value()",
            293
        );
    }
}

pub static HEAP_SNAPSHOT_TEST_SCOPE_INFO_PROPERTIES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_scope_info_properties_test_test_info() {
    *HEAP_SNAPSHOT_TEST_SCOPE_INFO_PROPERTIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"ScopeInfoProperties".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 170)).0), get_type_id_heap_snapshot_test(), SuiteApiResolver::<HeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 170), SuiteApiResolver::<HeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 170), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotTestScopeInfoPropertiesTest>(TestFactoryImpl::<HeapSnapshotTestScopeInfoPropertiesTest>::new_heap_snapshot_test_scope_info_properties_test())).0).release().cast())
    };
}

impl HeapSnapshotTestScopeInfoPropertiesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_TEST_SCOPE_INFO_PROPERTIES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotTestScopeInfoPropertiesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnGCTest {
    pub base: HeapSnapshotTest,
}

rt::derives!(HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnGCTest, base: HeapSnapshotTest);

impl HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnGCTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.heap_snapshot_on_gc.set(0);
        V8_FLAGS.heap_snapshot_path.set(c"/dev/null".p());
        let heap_profiler = TestWithIsolate::i_isolate(self).heap_mut().heap_profiler();
        let factory = TestWithIsolate::i_isolate(self).factory();
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithIsolate::i_isolate(self).heap_mut())
        );
        let tracked_address: usize;
        let tracked_id: u32;
        {
            let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
            let tracked = factory.new_js_object(
                DirectHandle::from_handle(TestWithIsolate::i_isolate(self).object_function()),
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            );
            TestWithIsolate::invoke_major_gc(self, Ptr::null());
            tracked_address = tracked.address();
            tracked_id = heap_profiler.get_snapshot_object_id(DirectHandle::from_handle_js_object(tracked));
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_u32(c"v8::HeapProfiler::kUnknownObjectId".p(), c"tracked_id".p(), UNKNOWN_OBJECT_ID_STATIC.p(), tracked_id.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                            317,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"tracked_id".p(), c"heap_profiler->heap_object_map()->FindEntry(tracked_address)".p(), tracked_id.p(), Ptr::to(&mut heap_profiler.heap_object_map().find_entry(tracked_address))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                        319,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
        expect_false!(
            heap_profiler.heap_object_map().contains_entry_with_id_for_testing(tracked_id),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"heap_profiler->heap_object_map()->ContainsEntryWithIdForTesting( tracked_id)",
            324
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"v8::HeapProfiler::kUnknownObjectId".p(), c"heap_profiler->heap_object_map()->FindEntry(tracked_address)".p(), UNKNOWN_OBJECT_ID_STATIC.p(), Ptr::to(&mut heap_profiler.heap_object_map().find_entry(tracked_address))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                    326,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static HEAP_SNAPSHOT_TEST_REMOVED_OBJECT_IS_DROPPED_FROM_HEAP_OBJECTS_MAP_ON_GC_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_removed_object_is_dropped_from_heap_objects_map_on_gc_test_test_info() {
    *HEAP_SNAPSHOT_TEST_REMOVED_OBJECT_IS_DROPPED_FROM_HEAP_OBJECTS_MAP_ON_GC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"RemovedObjectIsDroppedFromHeapObjectsMapOnGC".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 297)).0), get_type_id_heap_snapshot_test(), SuiteApiResolver::<HeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 297), SuiteApiResolver::<HeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 297), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnGCTest>(TestFactoryImpl::<HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnGCTest>::new_heap_snapshot_test_removed_object_is_dropped_from_heap_objects_map_on_gc_test())).0).release().cast())
    };
}

impl HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnGCTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_TEST_REMOVED_OBJECT_IS_DROPPED_FROM_HEAP_OBJECTS_MAP_ON_GC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnGCTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshotTest {
    pub base: HeapSnapshotTest,
}

rt::derives!(HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshotTest, base: HeapSnapshotTest);

impl HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshotTest {
    pub unsafe fn test_body(&self) {
        let heap_profiler = TestWithIsolate::i_isolate(self).heap_mut().heap_profiler();
        let factory = TestWithIsolate::i_isolate(self).factory();
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithIsolate::i_isolate(self).heap_mut())
        );
        let tracked_address: usize;
        let tracked_id: u32;
        {
            let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
            let tracked = factory.new_js_object(
                DirectHandle::from_handle(TestWithIsolate::i_isolate(self).object_function()),
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            );
            self.take_heap_snapshot();
            tracked_address = tracked.address();
            tracked_id = heap_profiler.get_snapshot_object_id(DirectHandle::from_handle_js_object(tracked));
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_u32(c"v8::HeapProfiler::kUnknownObjectId".p(), c"tracked_id".p(), UNKNOWN_OBJECT_ID_STATIC.p(), tracked_id.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                            347,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"tracked_id".p(), c"heap_profiler->heap_object_map()->FindEntry(tracked_address)".p(), tracked_id.p(), Ptr::to(&mut heap_profiler.heap_object_map().find_entry(tracked_address))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                        349,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        self.take_heap_snapshot();
        expect_false!(
            heap_profiler.heap_object_map().contains_entry_with_id_for_testing(tracked_id),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"heap_profiler->heap_object_map()->ContainsEntryWithIdForTesting( tracked_id)",
            354
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"v8::HeapProfiler::kUnknownObjectId".p(), c"heap_profiler->heap_object_map()->FindEntry(tracked_address)".p(), UNKNOWN_OBJECT_ID_STATIC.p(), Ptr::to(&mut heap_profiler.heap_object_map().find_entry(tracked_address))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                    356,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static HEAP_SNAPSHOT_TEST_REMOVED_OBJECT_IS_DROPPED_FROM_HEAP_OBJECTS_MAP_ON_TAKE_HEAP_SNAPSHOT_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_removed_object_is_dropped_from_heap_objects_map_on_take_heap_snapshot_test_test_info()
 {
    *HEAP_SNAPSHOT_TEST_REMOVED_OBJECT_IS_DROPPED_FROM_HEAP_OBJECTS_MAP_ON_TAKE_HEAP_SNAPSHOT_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"RemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshot".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 330)).0), get_type_id_heap_snapshot_test(), SuiteApiResolver::<HeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 330), SuiteApiResolver::<HeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 330), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshotTest>(TestFactoryImpl::<HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshotTest>::new_heap_snapshot_test_removed_object_is_dropped_from_heap_objects_map_on_take_heap_snapshot_test())).0).release().cast())
    };
}

impl HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshotTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            HEAP_SNAPSHOT_TEST_REMOVED_OBJECT_IS_DROPPED_FROM_HEAP_OBJECTS_MAP_ON_TAKE_HEAP_SNAPSHOT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: HeapSnapshotTestRemovedObjectIsDroppedFromHeapObjectsMapOnTakeHeapSnapshotTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestStringPropertiesTest {
    pub base: HeapSnapshotTest,
}

rt::derives!(HeapSnapshotTestStringPropertiesTest, base: HeapSnapshotTest);

impl HeapSnapshotTestStringPropertiesTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.heap_snapshot_string_limit.set(512);
        // Re-initialize StringsStorage to pick up the new flag value.
        TestWithIsolate::i_isolate(self).heap_mut().heap_profiler().delete_all_snapshots();
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        let one_byte_str = factory.new_string_from_ascii_checked(c"abc".p(), AllocationType::Young);
        let mut two_byte_chars: [u16; 4] = [b'a' as u16, b'b' as u16, b'c' as u16, 0x1234];
        let two_byte_str = factory
            .new_string_from_two_byte(
                Vector::with_data(two_byte_chars.p().cast(), arraysize!(two_byte_chars)),
                AllocationType::Young,
            )
            .to_handle_checked();
        rt::scoped!(vector<u8, allocator<u8>>, long_chars = vector::<u8, allocator<u8>>::with_n_and_value_2(600, Ptr::to(&mut b'a')));
        let truncated_str = factory
            .new_string_from_one_byte(
                Vector::with_data(long_chars.data_mut(), long_chars.size()),
                AllocationType::Young,
            )
            .to_handle_checked();
        rt::scoped!(vector<u8, allocator<u8>>, cons_chars_a = vector::<u8, allocator<u8>>::with_n_and_value_2(100, Ptr::to(&mut b'a')));
        rt::scoped!(vector<u8, allocator<u8>>, cons_chars_b = vector::<u8, allocator<u8>>::with_n_and_value_2(100, Ptr::to(&mut b'b')));
        let cons_part_a = factory
            .new_string_from_one_byte(
                Vector::with_data(cons_chars_a.data_mut(), cons_chars_a.size()),
                AllocationType::Young,
            )
            .to_handle_checked();
        let cons_part_b = factory
            .new_string_from_one_byte(
                Vector::with_data(cons_chars_b.data_mut(), cons_chars_b.size()),
                AllocationType::Young,
            )
            .to_handle_checked();
        let cons_str =
            factory.new_cons_string_left_handle(cons_part_a, cons_part_b, AllocationType::Young).to_handle_checked();
        let sliced_parent =
            factory.new_string_from_ascii_checked(c"abcdefghijklmnopqrstuvwxyz".p(), AllocationType::Young);
        let sliced_str = factory.new_proper_sub_string(DirectHandle::from_handle(sliced_parent), 2, 17);
        let snapshot = self.take_heap_snapshot();
        let one_byte = get_entry_for_heap_object(TestWithIsolate::i_isolate(self), snapshot, one_byte_str.deref().base);
        let two_byte = get_entry_for_heap_object(TestWithIsolate::i_isolate(self), snapshot, two_byte_str.deref().base);
        let truncated =
            get_entry_for_heap_object(TestWithIsolate::i_isolate(self), snapshot, truncated_str.deref().base);
        let cons = get_entry_for_heap_object(TestWithIsolate::i_isolate(self), snapshot, cons_str.deref().base);
        let sliced = get_entry_for_heap_object(TestWithIsolate::i_isolate(self), snapshot, sliced_str.deref().base);
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            one_byte.p(),
            HeapEntry,
            c"one_byte",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            411
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_optional::<i32, i32>(c"3".p(), c"GetIntEdge(one_byte, \"length\")".p(), Ptr::to(&mut 3), Ptr::to(&mut get_int_edge(one_byte, c"length".p()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                        412,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_false!(
            get_bool_edge(one_byte, c"truncated".p()).has_value(),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"GetBoolEdge(one_byte, \"truncated\").has_value()",
            413
        );
        expect_false!(
            get_int_edge(one_byte, c"hash".p()).has_value(),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"GetIntEdge(one_byte, \"hash\").has_value()",
            414
        );
        expect_false!(
            get_bool_edge(one_byte, c"two_byte_representation".p()).has_value(),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"GetBoolEdge(one_byte, \"two_byte_representation\").has_value()",
            415
        );
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            two_byte.p(),
            HeapEntry,
            c"two_byte",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            417
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_optional::<i32, i32>(c"4".p(), c"GetIntEdge(two_byte, \"length\")".p(), Ptr::to(&mut 4), Ptr::to(&mut get_int_edge(two_byte, c"length".p()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                        418,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_false!(
            get_int_edge(two_byte, c"hash".p()).has_value(),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"GetIntEdge(two_byte, \"hash\").has_value()",
            419
        );
        expect_true!(
            *Ptr::to(&mut get_bool_edge(two_byte, c"two_byte_representation".p())).value_move(),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"GetBoolEdge(two_byte, \"two_byte_representation\").value()",
            420
        );
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            truncated.p(),
            HeapEntry,
            c"truncated",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            422
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_optional::<i32, i32>(c"600".p(), c"GetIntEdge(truncated, \"length\")".p(), Ptr::to(&mut 600), Ptr::to(&mut get_int_edge(truncated, c"length".p()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                        423,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_true!(
            *Ptr::to(&mut get_bool_edge(truncated, c"truncated".p())).value_move(),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"GetBoolEdge(truncated, \"truncated\").value()",
            424
        );
        let hash = get_int_edge(truncated, c"hash".p());
        expect_true!(
            hash.has_value(),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"hash.has_value()",
            426
        );
        expect_eq!(
            Ptr::to(&mut (truncated_str.ensure_hash() as i32)),
            hash.value_mut(),
            i32,
            i32,
            c"static_cast<int>(truncated_str->EnsureHash())",
            c"hash.value()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            427
        );
        expect_eq!(
            Ptr::to(&mut 512),
            Ptr::to(&mut rt::strlen(truncated.name())),
            u32,
            usize,
            c"512u",
            c"strlen(truncated->name())",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            428
        );
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            cons.p(),
            HeapEntry,
            c"cons",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            430
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_optional::<i32, i32>(c"200".p(), c"GetIntEdge(cons, \"length\")".p(), Ptr::to(&mut 200), Ptr::to(&mut get_int_edge(cons, c"length".p()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                        431,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_false!(
            get_int_edge(cons, c"hash".p()).has_value(),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"GetIntEdge(cons, \"hash\").has_value()",
            432
        );
        expect_eq!(
            Ptr::to(&mut HeapEntryType::ConsString),
            Ptr::to(&mut cons.type_()),
            HeapEntryType,
            HeapEntryType,
            c"HeapEntry::kConsString",
            c"cons->type()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            433
        );
        expect_true!(
            has_named_edge(cons, c"first".p()),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"HasNamedEdge(*cons, \"first\")",
            434
        );
        expect_true!(
            has_named_edge(cons, c"second".p()),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"HasNamedEdge(*cons, \"second\")",
            435
        );
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            sliced.p(),
            HeapEntry,
            c"sliced",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            437
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_optional::<i32, i32>(c"15".p(), c"GetIntEdge(sliced, \"length\")".p(), Ptr::to(&mut 15), Ptr::to(&mut get_int_edge(sliced, c"length".p()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                        438,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_false!(
            get_int_edge(sliced, c"hash".p()).has_value(),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"GetIntEdge(sliced, \"hash\").has_value()",
            439
        );
        expect_eq!(
            Ptr::to(&mut HeapEntryType::SlicedString),
            Ptr::to(&mut sliced.type_()),
            HeapEntryType,
            HeapEntryType,
            c"HeapEntry::kSlicedString",
            c"sliced->type()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            440
        );
        expect_true_2!(
            has_named_edge(sliced, c"parent".p()),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"HasNamedEdge(*sliced, \"parent\")",
            441
        );
    }
}

pub static HEAP_SNAPSHOT_TEST_STRING_PROPERTIES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_string_properties_test_test_info() {
    *HEAP_SNAPSHOT_TEST_STRING_PROPERTIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"StringProperties".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 359)).0), get_type_id_heap_snapshot_test(), SuiteApiResolver::<HeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 359), SuiteApiResolver::<HeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 359), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotTestStringPropertiesTest>(TestFactoryImpl::<HeapSnapshotTestStringPropertiesTest>::new_heap_snapshot_test_string_properties_test())).0).release().cast())
    };
}

impl HeapSnapshotTestStringPropertiesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(HEAP_SNAPSHOT_TEST_STRING_PROPERTIES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotTestStringPropertiesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestSlicedStringOffsetTest {
    pub base: HeapSnapshotTest,
}

rt::derives!(HeapSnapshotTestSlicedStringOffsetTest, base: HeapSnapshotTest);

impl HeapSnapshotTestSlicedStringOffsetTest {
    pub unsafe fn test_body(&self) {
        if !FlagValues::STRING_SLICES.to_value() {
            return;
        }
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        let parent = factory.new_string_from_ascii_checked(c"abcdefghijklmnopqrstuvwxyz".p(), AllocationType::Young);
        let sliced = factory.new_proper_sub_string(DirectHandle::from_handle(parent), 5, 20);
        let snapshot = self.take_heap_snapshot();
        // The value of a sliced string can be reconstructed from its parent, offset
        // and length.
        let entry = get_entry_for_heap_object(TestWithIsolate::i_isolate(self), snapshot, sliced.deref().base);
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            entry.p(),
            HeapEntry,
            c"entry",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            458
        );
        expect_eq!(
            Ptr::to(&mut HeapEntryType::SlicedString),
            Ptr::to(&mut entry.type_()),
            HeapEntryType,
            HeapEntryType,
            c"HeapEntry::kSlicedString",
            c"entry->type()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            459
        );
        expect_true!(
            has_named_edge(entry, c"parent".p()),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"HasNamedEdge(*entry, \"parent\")",
            460
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_optional::<i32, i32>(c"5".p(), c"GetIntEdge(entry, \"offset\")".p(), Ptr::to(&mut 5), Ptr::to(&mut get_int_edge(entry, c"offset".p()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                        461,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_optional::<i32, i32>(c"15".p(), c"GetIntEdge(entry, \"length\")".p(), Ptr::to(&mut 15), Ptr::to(&mut get_int_edge(entry, c"length".p()))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                    462,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static HEAP_SNAPSHOT_TEST_SLICED_STRING_OFFSET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_sliced_string_offset_test_test_info() {
    *HEAP_SNAPSHOT_TEST_SLICED_STRING_OFFSET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"SlicedStringOffset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 444)).0), get_type_id_heap_snapshot_test(), SuiteApiResolver::<HeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 444), SuiteApiResolver::<HeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 444), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotTestSlicedStringOffsetTest>(TestFactoryImpl::<HeapSnapshotTestSlicedStringOffsetTest>::new_heap_snapshot_test_sliced_string_offset_test())).0).release().cast())
    };
}

impl HeapSnapshotTestSlicedStringOffsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_TEST_SLICED_STRING_OFFSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotTestSlicedStringOffsetTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestScriptNameTest {
    pub base: HeapSnapshotTest,
}

rt::derives!(HeapSnapshotTestScriptNameTest, base: HeapSnapshotTest);

impl HeapSnapshotTestScriptNameTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let context = self.v8_context();
        // 1. Anonymous script
        TestWithIsolate::run_js(self, c"const anonymous_script_var = 1;".p());
        // 2. Named script
        let source = TestWithIsolate::new_string(self, c"const named_script_var = 2;".p());
        let origin_url = TestWithIsolate::new_string(self, c"foo.js".p());
        let v8_script = TestWithIsolate::compile_with_origin(self, source, origin_url, false);
        IGNORE_STATIC.p().assign(Ptr::to(&mut v8_script.run(context)));
        // Extract the internal Script object for the named script.
        let fun = Utils::open_handle_script(v8_script.deref());
        let script_obj = TaggedObject::from_tagged_impl(fun.shared().script().base);
        assert_true!(
            is_script(script_obj),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"IsScript(script_obj)",
            482
        );
        let script = cast::<Script, Object, _, Tagged<Script>>(script_obj);
        let snapshot = self.take_heap_snapshot();
        // Verify the named Script entry in the snapshot.
        let entry = get_entry_for_heap_object(TestWithIsolate::i_isolate(self), snapshot, script.base);
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            entry.p(),
            HeapEntry,
            c"entry",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            489
        );
        expect_eq!(
            Ptr::to(&mut HeapEntryType::Code),
            Ptr::to(&mut entry.type_()),
            HeapEntryType,
            HeapEntryType,
            c"HeapEntry::kCode",
            c"entry->type()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            490
        );
        expect_streq!(
            c"system / Script / foo.js".p(),
            entry.name(),
            c"\"system / Script / foo.js\"",
            c"entry->name()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            491
        );
        // Verify that at least one anonymous Script entry exists.
        let anonymous_entry = get_entry_by_name(snapshot, c"system / Script".p(), optional_2::from_nullopt_t(NULLOPT));
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            anonymous_entry.p(),
            HeapEntry,
            c"anonymous_entry",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            496
        );
        expect_eq_2!(
            Ptr::to(&mut HeapEntryType::Code),
            Ptr::to(&mut anonymous_entry.type_()),
            HeapEntryType,
            HeapEntryType,
            c"HeapEntry::kCode",
            c"anonymous_entry->type()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            497
        );
    }
}

pub static HEAP_SNAPSHOT_TEST_SCRIPT_NAME_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_script_name_test_test_info() {
    *HEAP_SNAPSHOT_TEST_SCRIPT_NAME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ScriptName".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    465,
                ))
                .0,
            ),
            get_type_id_heap_snapshot_test(),
            SuiteApiResolver::<HeapSnapshotTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                465,
            ),
            SuiteApiResolver::<HeapSnapshotTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                465,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotTestScriptNameTest>(
                    TestFactoryImpl::<HeapSnapshotTestScriptNameTest>::new_heap_snapshot_test_script_name_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl HeapSnapshotTestScriptNameTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(HEAP_SNAPSHOT_TEST_SCRIPT_NAME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: HeapSnapshotTestScriptNameTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestLongScriptNameTest {
    pub base: HeapSnapshotTest,
}

rt::derives!(HeapSnapshotTestLongScriptNameTest, base: HeapSnapshotTest);

impl HeapSnapshotTestLongScriptNameTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let context = self.v8_context();
        // Set string limit to unlimited to allow very long names.
        V8_FLAGS.heap_snapshot_string_limit.set(0);
        // Re-initialize StringsStorage to pick up the new flag value.
        TestWithIsolate::i_isolate(self).heap_mut().heap_profiler().delete_all_snapshots();
        // Create a 5000-character script name.
        rt::scoped!(string, long_name_str = string::with_n(5000, b'a' as i8, rt::zeroed!(allocator<i8>)));
        let source = TestWithIsolate::new_string(self, c"const long_script_var = 3;".p());
        let origin_url = TestWithIsolate::new_string(self, long_name_str.c_str());
        let v8_script = TestWithIsolate::compile_with_origin(self, source, origin_url, false);
        IGNORE_STATIC.p().assign(Ptr::to(&mut v8_script.run(context)));
        // Extract the internal Script object.
        let fun = Utils::open_handle_script(v8_script.deref());
        let script_obj = TaggedObject::from_tagged_impl(fun.shared().script().base);
        assert_true!(
            is_script(script_obj),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"IsScript(script_obj)",
            520
        );
        let script = cast::<Script, Object, _, Tagged<Script>>(script_obj);
        let snapshot = self.take_heap_snapshot();
        // Verify the Script entry in the snapshot.
        let entry = get_entry_for_heap_object(TestWithIsolate::i_isolate(self), snapshot, script.base);
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            entry.p(),
            HeapEntry,
            c"entry",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            527
        );
        expect_eq!(
            Ptr::to(&mut HeapEntryType::Code),
            Ptr::to(&mut entry.type_()),
            HeapEntryType,
            HeapEntryType,
            c"HeapEntry::kCode",
            c"entry->type()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            528
        );
        // The name should start with the prefix, but be truncated to 4095 characters.
        rt::scoped!(
            string,
            expected_prefix = string::with_value(c"system / Script / ".p(), rt::zeroed!(allocator<i8>))
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut strncmp(entry.name().raw(), expected_prefix.c_str().raw(), expected_prefix.length())),
            i32,
            i32,
            c"0",
            c"strncmp(entry->name(), expected_prefix.c_str(), expected_prefix.length())",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            533
        );
        expect_eq!(
            Ptr::to(&mut 4095),
            Ptr::to(&mut rt::strlen(entry.name())),
            u32,
            usize,
            c"4095u",
            c"strlen(entry->name())",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            534
        );
        // It should NOT be the raw format string.
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_strne(c"\"%s / %s\"".p(), c"entry->name()".p(), c"%s / %s".p(), entry.name()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                    536,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static HEAP_SNAPSHOT_TEST_LONG_SCRIPT_NAME_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_long_script_name_test_test_info() {
    *HEAP_SNAPSHOT_TEST_LONG_SCRIPT_NAME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LongScriptName".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    500,
                ))
                .0,
            ),
            get_type_id_heap_snapshot_test(),
            SuiteApiResolver::<HeapSnapshotTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                500,
            ),
            SuiteApiResolver::<HeapSnapshotTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                500,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotTestLongScriptNameTest>(
                    TestFactoryImpl::<HeapSnapshotTestLongScriptNameTest>::new_heap_snapshot_test_long_script_name_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl HeapSnapshotTestLongScriptNameTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(HEAP_SNAPSHOT_TEST_LONG_SCRIPT_NAME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotTestLongScriptNameTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestEphemeronHashTableEdgesTest {
    pub base: HeapSnapshotTest,
}

rt::derives!(HeapSnapshotTestEphemeronHashTableEdgesTest, base: HeapSnapshotTest);

impl HeapSnapshotTestEphemeronHashTableEdgesTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        let weak_map_val = TestWithIsolate::run_js(self, c"const weak_map = new WeakMap(); weak_map".p());
        let key_val = TestWithIsolate::run_js(self, c"const key = {name: 'my_key'}; key".p());
        let val_val = TestWithIsolate::run_js(self, c"const val = {name: 'my_val'}; val".p());
        let weak_map =
            cast::<JSWeakMap, Object, _, Handle_2<JSWeakMap>>(Utils::open_handle_data(weak_map_val.deref().cast()));
        let key = cast::<JSObject, Object, _, Handle_2<JSObject>>(Utils::open_handle_data(key_val.deref().cast()));
        let val = cast::<JSObject, Object, _, Handle_2<JSObject>>(Utils::open_handle_data(val_val.deref().cast()));
        TestWithIsolate::run_js(self, c"weak_map.set(key, val);".p());
        let snapshot = self.take_heap_snapshot();
        let weak_map_entry =
            get_entry_for_heap_object(TestWithIsolate::i_isolate(self), snapshot, weak_map.deref().base);
        let key_entry = get_entry_for_heap_object(TestWithIsolate::i_isolate(self), snapshot, key.deref().base);
        let val_entry = get_entry_for_heap_object(TestWithIsolate::i_isolate(self), snapshot, val.deref().base);
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            weak_map_entry.p(),
            HeapEntry,
            c"weak_map_entry",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            561
        );
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            key_entry.p(),
            HeapEntry,
            c"key_entry",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            562
        );
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            val_entry.p(),
            HeapEntry,
            c"val_entry",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            563
        );
        // The WeakMap has 3 edges: map + proto + table.
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut weak_map_entry.children_count()),
            i32,
            i32,
            c"3",
            c"weak_map_entry->children_count()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            566
        );
        expect_eq_6!(
            Ptr::null(),
            find_first_edge_to(weak_map_entry, key_entry),
            HeapGraphEdge,
            c"FindFirstEdgeTo(*weak_map_entry, *key_entry)",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            567
        );
        expect_eq_6!(
            Ptr::null(),
            find_first_edge_to(weak_map_entry, val_entry),
            HeapGraphEdge,
            c"FindFirstEdgeTo(*weak_map_entry, *val_entry)",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            568
        );
        let table = cast::<EphemeronHashTable, Object, _, Tagged<EphemeronHashTable>>(weak_map.table());
        let table_entry = get_entry_for_heap_object(TestWithIsolate::i_isolate(self), snapshot, table.base);
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            table_entry.p(),
            HeapEntry,
            c"table_entry",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            573
        );
        // There should be exactly 2 edges: 1) the map and 2) the ephemeron edge from
        // table -> value.
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut table_entry.children_count()),
            i32,
            i32,
            c"2",
            c"table_entry->children_count()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            577
        );
        // Verify that there are NO edges from table to key.
        let table_to_key_edge = find_first_edge_to(table_entry, key_entry);
        expect_eq_6!(
            Ptr::null(),
            table_to_key_edge,
            HeapGraphEdge,
            c"table_to_key_edge",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            582
        );
        let mut expected_name = rt::room!(string);
        {
            rt::scoped!(string, t = string::with_value(key_entry.name(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = add_str(c" / part of key (".p(), t.p()));
            rt::object!(string, t_3 = add_string(t_2, c" @".p()));
            rt::temp!(t_4, string);
            rt::object!(
                string,
                t_5 = add_string_string(t_3, {
                    to_string_u32(t_4.p().raw(), key_entry.id());
                    t_4.live()
                })
            );
            rt::object!(string, t_6 = add_string(t_5, c") -> value (".p()));
            rt::scoped!(string, t_7 = string::with_value(val_entry.name(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_8 = add_string_string(t_6, t_7.p()));
            rt::object!(string, t_9 = add_string(t_8, c" @".p()));
            rt::temp!(t_10, string);
            rt::object!(
                string,
                t_11 = add_string_string(t_9, {
                    to_string_u32(t_10.p().raw(), val_entry.id());
                    t_10.live()
                })
            );
            rt::object!(string, t_12 = add_string(t_11, c") pair in WeakMap (table @".p()));
            rt::temp!(t_13, string);
            rt::object!(
                string,
                t_14 = add_string_string(t_12, {
                    to_string_u32(t_13.p().raw(), table_entry.id());
                    t_13.live()
                })
            );
            add_string(expected_name.p(), t_14, c")".p());
        }
        let _expected_name = rt::guard(expected_name.p());
        // Verify that the only edge from table to val is the ephemeron edge.
        let table_to_val_edge = find_first_edge_to(table_entry, val_entry);
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            table_to_val_edge.p(),
            HeapGraphEdge,
            c"table_to_val_edge",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            593
        );
        expect_eq!(
            Ptr::to(&mut HeapGraphEdgeType::Internal),
            Ptr::to(&mut table_to_val_edge.type_()),
            HeapGraphEdgeType,
            HeapGraphEdgeType,
            c"HeapGraphEdge::kInternal",
            c"table_to_val_edge->type()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            594
        );
        expect_true!(
            string_view::from_value(table_to_val_edge.name()).ends_with(expected_name.to_basic_string_view()),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"std::string_view(table_to_val_edge->name()).ends_with(expected_name)",
            596
        );
        // Verify that the edge from key to val is the ephemeron edge.
        let key_to_val_edge = find_first_edge_to(key_entry, val_entry);
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            key_to_val_edge.p(),
            HeapGraphEdge,
            c"key_to_val_edge",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            601
        );
        expect_eq!(
            Ptr::to(&mut HeapGraphEdgeType::Internal),
            Ptr::to(&mut key_to_val_edge.type_()),
            HeapGraphEdgeType,
            HeapGraphEdgeType,
            c"HeapGraphEdge::kInternal",
            c"key_to_val_edge->type()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            602
        );
        expect_true_2!(
            string_view::from_value(key_to_val_edge.name()).ends_with(expected_name.to_basic_string_view()),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"std::string_view(key_to_val_edge->name()).ends_with(expected_name)",
            604
        );
    }
}

pub static HEAP_SNAPSHOT_TEST_EPHEMERON_HASH_TABLE_EDGES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_ephemeron_hash_table_edges_test_test_info() {
    *HEAP_SNAPSHOT_TEST_EPHEMERON_HASH_TABLE_EDGES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"EphemeronHashTableEdges".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 539)).0), get_type_id_heap_snapshot_test(), SuiteApiResolver::<HeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 539), SuiteApiResolver::<HeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 539), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotTestEphemeronHashTableEdgesTest>(TestFactoryImpl::<HeapSnapshotTestEphemeronHashTableEdgesTest>::new_heap_snapshot_test_ephemeron_hash_table_edges_test())).0).release().cast())
    };
}

impl HeapSnapshotTestEphemeronHashTableEdgesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_TEST_EPHEMERON_HASH_TABLE_EDGES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotTestEphemeronHashTableEdgesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotSharedHeapTestClientIsolateSnapshotTest {
    pub base: TestJSSharedMemoryWithIsolate,
}

rt::derives!(HeapSnapshotSharedHeapTestClientIsolateSnapshotTest, base: TestJSSharedMemoryWithIsolate);

impl HeapSnapshotSharedHeapTestClientIsolateSnapshotTest {
    pub unsafe fn test_body(&self) {
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, false));
        let client_isolate = isolate_wrapper.isolate();
        let i_client_isolate = client_isolate.cast::<Isolate>();
        expect_false!(
            i_client_isolate.is_shared_space_isolate(),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"i_client_isolate->is_shared_space_isolate()",
            614
        );
        let _isolate_scope = rt::scoped(IsolateScope::new(client_isolate));
        let _handle_scope = rt::scoped(HandleScope::new(i_client_isolate));
        let context = Context::make(
            client_isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        i_client_isolate.factory().new_fixed_array(10, AllocationType::SharedOld, AllocationHint::new());
        let heap_profiler = i_client_isolate.heap_mut().heap_profiler();
        let options = HeapSnapshotOptions::new();
        let snapshot = heap_profiler.take_snapshot(options);
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            snapshot.p(),
            HeapSnapshot,
            c"snapshot",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            627
        );
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_gt_usize_u32(c"snapshot->entries().size()".p(), c"0u".p(), Ptr::to(&mut snapshot.entries_mut().size()), Ptr::to(&mut 0)));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                    628,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static HEAP_SNAPSHOT_SHARED_HEAP_TEST_CLIENT_ISOLATE_SNAPSHOT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_shared_heap_test_client_isolate_snapshot_test_test_info() {
    *HEAP_SNAPSHOT_SHARED_HEAP_TEST_CLIENT_ISOLATE_SNAPSHOT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotSharedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"ClientIsolateSnapshot".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 610)).0), get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 610), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 610), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotSharedHeapTestClientIsolateSnapshotTest>(TestFactoryImpl::<HeapSnapshotSharedHeapTestClientIsolateSnapshotTest>::new_heap_snapshot_shared_heap_test_client_isolate_snapshot_test())).0).release().cast())
    };
}

impl HeapSnapshotSharedHeapTestClientIsolateSnapshotTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestJSSharedMemoryWithIsolate::construct_test_js_shared_memory_with_platform(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_SHARED_HEAP_TEST_CLIENT_ISOLATE_SNAPSHOT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestJSSharedMemoryWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotSharedHeapTestClientIsolateSnapshotTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotSharedHeapTestMainIsolateSnapshotTest {
    pub base: TestJSSharedMemoryWithIsolate,
}

rt::derives!(HeapSnapshotSharedHeapTestMainIsolateSnapshotTest, base: TestJSSharedMemoryWithIsolate);

impl HeapSnapshotSharedHeapTestMainIsolateSnapshotTest {
    pub unsafe fn test_body(&self) {
        expect_true!(
            WithIsolateScopeMixin::<
                WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self)
            .is_shared_space_isolate(),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"i_isolate()->is_shared_space_isolate()",
            632
        );
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
            WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self)));
        let context = Context::make(
            WithIsolateMixin::<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        WithIsolateScopeMixin::<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>::i_isolate(self).factory().new_fixed_array(10, AllocationType::SharedOld, AllocationHint::new());
        let heap_profiler = WithIsolateScopeMixin::<
            WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self)
        .heap_mut()
        .heap_profiler();
        let options = HeapSnapshotOptions::new();
        let snapshot = heap_profiler.take_snapshot(options);
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            snapshot.p(),
            HeapSnapshot,
            c"snapshot",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            644
        );
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_gt_usize_u32(c"snapshot->entries().size()".p(), c"0u".p(), Ptr::to(&mut snapshot.entries_mut().size()), Ptr::to(&mut 0)));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                    645,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static HEAP_SNAPSHOT_SHARED_HEAP_TEST_MAIN_ISOLATE_SNAPSHOT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_shared_heap_test_main_isolate_snapshot_test_test_info() {
    *HEAP_SNAPSHOT_SHARED_HEAP_TEST_MAIN_ISOLATE_SNAPSHOT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotSharedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"MainIsolateSnapshot".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 631)).0), get_type_id_test_js_shared_memory_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 631), SuiteApiResolver::<TestJSSharedMemoryWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 631), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotSharedHeapTestMainIsolateSnapshotTest>(TestFactoryImpl::<HeapSnapshotSharedHeapTestMainIsolateSnapshotTest>::new_heap_snapshot_shared_heap_test_main_isolate_snapshot_test())).0).release().cast())
    };
}

impl HeapSnapshotSharedHeapTestMainIsolateSnapshotTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestJSSharedMemoryWithIsolate::construct_test_js_shared_memory_with_platform(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_SHARED_HEAP_TEST_MAIN_ISOLATE_SNAPSHOT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestJSSharedMemoryWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotSharedHeapTestMainIsolateSnapshotTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestScriptMetadataTest {
    pub base: HeapSnapshotTest,
}

rt::derives!(HeapSnapshotTestScriptMetadataTest, base: HeapSnapshotTest);

impl HeapSnapshotTestScriptMetadataTest {
    pub unsafe fn test_body(&self) {
        let _handle_scope = rt::scoped(v8_local_handle::HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        // Compile a script.
        let source = TestWithIsolate::new_string(self, c"var a = 1;".p());
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, c"test-script.js".p())),
                0,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        let script = Ptr::to(&mut v8_script::Script::compile(self.context(), source, origin)).to_local_checked();
        Ptr::to(&mut script.run(self.context())).to_local_checked();
        // Get internal Script object.
        let fun = cast::<JSFunction, JSFunction, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_script(
            script.deref(),
        ));
        let i_script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(fun.shared().script()),
            TestWithIsolate::i_isolate(self),
        );
        let mut bool_edges: [Ptr<i8>; 8] = [
            c"is_repl_mode".p(),
            c"break_on_entry".p(),
            c"produce_compile_hints".p(),
            c"deserialized".p(),
            c"origin_is_shared_cross_origin".p(),
            c"origin_is_opaque".p(),
            c"origin_is_wasm".p(),
            c"origin_is_module".p(),
        ];
        // 1. Verify default values (mostly false, state is compiled).
        let snapshot = self.take_heap_snapshot();
        let script_entry = get_entry_for_heap_object(TestWithIsolate::i_isolate(self), snapshot, i_script.deref().base);
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            script_entry.p(),
            HeapEntry,
            c"script_entry",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            684
        );
        // Default state should be compiled.
        let compilation_state = get_int_edge(script_entry, c"compilation_state".p());
        assert_true!(
            compilation_state.has_value(),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"compilation_state.has_value()",
            689
        );
        expect_eq!(
            Ptr::to(&mut (ScriptCompilationState::Compiled as i32)),
            compilation_state.value_mut(),
            i32,
            i32,
            c"static_cast<int>(Script::CompilationState::kCompiled)",
            c"compilation_state.value()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            691
        );
        let state_name_edge = get_named_edge(script_entry, c"compilation_state_name".p());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            state_name_edge.p(),
            HeapGraphEdge,
            c"state_name_edge",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            695
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, Ptr<i8>, FormatForComparisonStr>(c"std::string(\"compiled\")".p(), c"state_name_edge->to()->name()".p(), Ptr::to(&mut rt::scoped(string::with_value(c"compiled".p(), rt::zeroed!(allocator<i8>))).0), Ptr::to(&mut state_name_edge.to().name())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                        696,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Defaults should be false.
        for edge_name in rt::values_in(bool_edges.p()) {
            let val = get_bool_edge(script_entry, edge_name);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(val.has_value()),
                        expected_result: true
                    }
                );
                if !gtest_are_.to_bool() {
                    {
                        rt::object!(t = Message::construct());
                        let a = t.shl_i8_array::<17>(Ptr::new(rt::literal(b"Edge not found: \0"))).shl_4(edge_name);
                        let a_2 = string_view::of(c"../../test/unittests/profiler/heap-snapshot-unittest.cc");
                        rt::object!(
                            string,
                            t_2 = get_bool_assertion_failure_message(
                                gtest_are_.assertion_result.p(),
                                c"val.has_value()".p(),
                                c"false".p(),
                                c"true".p()
                            )
                        );
                        rt::object!(
                            t_3 = AssertHelper::construct_string_view(
                                TestPartResultType::FatalFailure,
                                a_2,
                                701,
                                t_2.to_basic_string_view()
                            )
                        );
                        t_3.assign(a);
                    }
                    return;
                }
            }
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(*val.value_mut()),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = t.shl_i8_array::<26>(Ptr::new(rt::literal(b"Edge is true by default: \0"))).shl_4(edge_name);
                let a_2 = string_view::of(c"../../test/unittests/profiler/heap-snapshot-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"val.value()".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a_2,
                        702,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(a);
            }
        }
        // Set metadata flags.
        i_script.set_compilation_state(ScriptCompilationState::Initial);
        i_script.set_is_repl_mode(true);
        i_script.set_break_on_entry(true);
        i_script.set_produce_compile_hints(true);
        i_script.set_deserialized(true);
        i_script.set_origin_options(ScriptOriginOptions::with_is_shared_cross_origin(true, true, true, true));
        // 2. Verify modified values (true, state is initial).
        let snapshot = self.take_heap_snapshot();
        let script_entry = get_entry_for_heap_object(TestWithIsolate::i_isolate(self), snapshot, i_script.deref().base);
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            script_entry.p(),
            HeapEntry,
            c"script_entry",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            721
        );
        // Verify compilation_state is "initial"
        let compilation_state = get_int_edge(script_entry, c"compilation_state".p());
        assert_true!(
            compilation_state.has_value(),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"compilation_state.has_value()",
            726
        );
        expect_eq!(
            Ptr::to(&mut (ScriptCompilationState::Initial as i32)),
            compilation_state.value_mut(),
            i32,
            i32,
            c"static_cast<int>(Script::CompilationState::kInitial)",
            c"compilation_state.value()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            728
        );
        let state_name_edge = get_named_edge(script_entry, c"compilation_state_name".p());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            state_name_edge.p(),
            HeapGraphEdge,
            c"state_name_edge",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            732
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, Ptr<i8>, FormatForComparisonStr>(c"std::string(\"initial\")".p(), c"state_name_edge->to()->name()".p(), Ptr::to(&mut rt::scoped(string::with_value(c"initial".p(), rt::zeroed!(allocator<i8>))).0), Ptr::to(&mut state_name_edge.to().name())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                        733,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Verify booleans are true.
        for edge_name in rt::values_in(bool_edges.p()) {
            let val = get_bool_edge(script_entry, edge_name);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(val.has_value()),
                        expected_result: true
                    }
                );
                if !gtest_are_.to_bool() {
                    {
                        rt::object!(t = Message::construct());
                        let a = t.shl_i8_array::<17>(Ptr::new(rt::literal(b"Edge not found: \0"))).shl_4(edge_name);
                        let a_2 = string_view::of(c"../../test/unittests/profiler/heap-snapshot-unittest.cc");
                        rt::object!(
                            string,
                            t_2 = get_bool_assertion_failure_message(
                                gtest_are_.assertion_result.p(),
                                c"val.has_value()".p(),
                                c"false".p(),
                                c"true".p()
                            )
                        );
                        rt::object!(
                            t_3 = AssertHelper::construct_string_view(
                                TestPartResultType::FatalFailure,
                                a_2,
                                738,
                                t_2.to_basic_string_view()
                            )
                        );
                        t_3.assign(a);
                    }
                    return;
                }
            }
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(*val.value_mut()),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = t.shl_i8_array::<16>(Ptr::new(rt::literal(b"Edge is false: \0"))).shl_4(edge_name);
                let a_2 = string_view::of(c"../../test/unittests/profiler/heap-snapshot-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"val.value()".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a_2,
                        739,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(a);
            }
        }
    }
}

pub static HEAP_SNAPSHOT_TEST_SCRIPT_METADATA_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_script_metadata_test_test_info() {
    *HEAP_SNAPSHOT_TEST_SCRIPT_METADATA_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ScriptMetadata".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    650,
                ))
                .0,
            ),
            get_type_id_heap_snapshot_test(),
            SuiteApiResolver::<HeapSnapshotTest>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                650,
            ),
            SuiteApiResolver::<HeapSnapshotTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                650,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotTestScriptMetadataTest>(
                    TestFactoryImpl::<HeapSnapshotTestScriptMetadataTest>::new_heap_snapshot_test_script_metadata_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl HeapSnapshotTestScriptMetadataTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(HEAP_SNAPSHOT_TEST_SCRIPT_METADATA_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotTestScriptMetadataTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestInstructionStreamReferencesTest {
    pub base: HeapSnapshotTest,
}

rt::derives!(HeapSnapshotTestInstructionStreamReferencesTest, base: HeapSnapshotTest);

impl HeapSnapshotTestInstructionStreamReferencesTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.jitless.to_value() {
            return;
        }
        V8_FLAGS.allow_natives_syntax.set(true);
        TestWithIsolate::run_js(self, c"function bar(x) { return x.a + 1; }\nfunction foo(obj) { return bar(obj) + 'constant_string'; }\nlet obj = {a: 1};\n%NeverOptimizeFunction(bar);\n%PrepareFunctionForOptimization(foo);\nbar(obj);\nfoo(obj);\n%OptimizeFunctionOnNextCall(foo);\nfoo(obj);\n".p());
        let snapshot = self.take_heap_snapshot();
        let foo_entry = get_entry_by_name(snapshot, c"foo".p(), optional_2::from_value(HeapEntryType::Closure));
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            foo_entry.p(),
            HeapEntry,
            c"foo_entry",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            762
        );
        let code_edge = get_named_edge(foo_entry, c"code".p());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            code_edge.p(),
            HeapGraphEdge,
            c"code_edge",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            765
        );
        let code_entry = code_edge.to();
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            code_entry.p(),
            HeapEntry,
            c"code_entry",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            767
        );
        let istream_edge = get_named_edge(code_entry, c"instruction_stream".p());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            istream_edge.p(),
            HeapGraphEdge,
            c"istream_edge",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            771
        );
        let istream_entry = istream_edge.to();
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            istream_entry.p(),
            HeapEntry,
            c"istream_entry",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            773
        );
        let back_code_edge = get_named_edge(istream_entry, c"code".p());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            back_code_edge.p(),
            HeapGraphEdge,
            c"back_code_edge",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            776
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<HeapEntry>, Ptr<HeapEntry>, ()>(c"code_entry".p(), c"back_code_edge->to()".p(), code_entry.p(), Ptr::to(&mut back_code_edge.to())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                        777,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let reloc_info_edge = get_named_edge(istream_entry, c"relocation_info".p());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            reloc_info_edge.p(),
            HeapGraphEdge,
            c"reloc_info_edge",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            781
        );
        expect_eq!(
            Ptr::to(&mut HeapGraphEdgeType::Internal),
            Ptr::to(&mut reloc_info_edge.type_()),
            HeapGraphEdgeType,
            HeapGraphEdgeType,
            c"HeapGraphEdge::kInternal",
            c"reloc_info_edge->type()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            782
        );
        // foo has a weak edge to bar's InstructionStream.
        let bar_entry = get_entry_by_name(snapshot, c"bar".p(), optional_2::from_value(HeapEntryType::Closure));
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            bar_entry.p(),
            HeapEntry,
            c"bar_entry",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            787
        );
        let bar_code_edge = get_named_edge(bar_entry, c"code".p());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            bar_code_edge.p(),
            HeapGraphEdge,
            c"bar_code_edge",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            790
        );
        let bar_code_entry = bar_code_edge.to();
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            bar_code_entry.p(),
            HeapEntry,
            c"bar_code_entry",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            792
        );
        let call_edge = find_first_edge_to(istream_entry, bar_entry);
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            call_edge.p(),
            HeapGraphEdge,
            c"call_edge",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            795
        );
        expect_eq!(
            Ptr::to(&mut HeapGraphEdgeType::Weak),
            Ptr::to(&mut call_edge.type_()),
            HeapGraphEdgeType,
            HeapGraphEdgeType,
            c"HeapGraphEdge::kWeak",
            c"call_edge->type()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            796
        );
        // foo should also reference the string "constant_string".
        let string_entry = get_entry_by_name(snapshot, c"constant_string".p(), optional_2::from_nullopt_t(NULLOPT));
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            string_entry.p(),
            HeapEntry,
            c"string_entry",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            800
        );
        let string_edge = find_first_edge_to(istream_entry, string_entry);
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            string_edge.p(),
            HeapGraphEdge,
            c"string_edge",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            804
        );
        expect_eq!(
            Ptr::to(&mut HeapGraphEdgeType::Hidden),
            Ptr::to(&mut string_edge.type_()),
            HeapGraphEdgeType,
            HeapGraphEdgeType,
            c"HeapGraphEdge::kHidden",
            c"string_edge->type()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            805
        );
        let mut hidden_edge_count: i32 = 0;
        let mut weak_edge_count: i32 = 0;
        let mut i: i32 = 0;
        while i < istream_entry.children_count() {
            let edge = istream_entry.child(i);
            // extract_instruction_stream_references emits RelocInfo edges as either weak
            // or hidden. The code and relocation_info fields are emitted as internal
            // edges.
            expect_true!(matches!(edge.type_(), HeapGraphEdgeType::Internal) || matches!(edge.type_(), HeapGraphEdgeType::Hidden) || matches!(edge.type_(), HeapGraphEdgeType::Weak), c"../../test/unittests/profiler/heap-snapshot-unittest.cc", c"edge->type() == HeapGraphEdge::kInternal || edge->type() == HeapGraphEdge::kHidden || edge->type() == HeapGraphEdge::kWeak", 816);
            if matches!(edge.type_(), HeapGraphEdgeType::Hidden) {
                hidden_edge_count = hidden_edge_count.wrapping_add(1);
            } else if matches!(edge.type_(), HeapGraphEdgeType::Weak) {
                weak_edge_count = weak_edge_count.wrapping_add(1);
            }
            i += 1;
        }
        expect_gt!(
            hidden_edge_count.p(),
            Ptr::to(&mut 0),
            c"hidden_edge_count",
            c"0",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            823
        );
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_gt_i32(c"weak_edge_count".p(), c"0".p(), weak_edge_count.p(), Ptr::to(&mut 0)));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                    824,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static HEAP_SNAPSHOT_TEST_INSTRUCTION_STREAM_REFERENCES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_instruction_stream_references_test_test_info() {
    *HEAP_SNAPSHOT_TEST_INSTRUCTION_STREAM_REFERENCES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"InstructionStreamReferences".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 744)).0), get_type_id_heap_snapshot_test(), SuiteApiResolver::<HeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 744), SuiteApiResolver::<HeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 744), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotTestInstructionStreamReferencesTest>(TestFactoryImpl::<HeapSnapshotTestInstructionStreamReferencesTest>::new_heap_snapshot_test_instruction_stream_references_test())).0).release().cast())
    };
}

impl HeapSnapshotTestInstructionStreamReferencesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_TEST_INSTRUCTION_STREAM_REFERENCES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotTestInstructionStreamReferencesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub unsafe fn get_closure_context(snapshot: Ptr<HeapSnapshot>, name: Ptr<i8>) -> Ptr<HeapEntry> {
    let closure = get_entry_by_name(snapshot, name, optional_2::from_value(HeapEntryType::Closure));
    if closure.is_null() {
        return Ptr::null();
    }
    let context_edge = get_named_edge(closure, c"context".p());
    if context_edge.is_null() {
        return Ptr::null();
    }
    context_edge.to()
}

pub unsafe fn assert_context_type(
    context_entry: Ptr<HeapEntry>,
    expected_instance_type: InstanceType,
    expected_instance_type_name: Ptr<i8>,
    expected_scope_type: ScopeType,
    expected_scope_type_name: Ptr<i8>,
) {
    assert_ne!(
        Ptr::to(&mut Ptr::null()),
        context_entry.p(),
        HeapEntry,
        c"context_entry",
        c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
        841
    );
    let map_edge = get_named_edge(context_entry, c"map".p());
    assert_ne!(
        Ptr::to(&mut Ptr::null()),
        map_edge.p(),
        HeapGraphEdge,
        c"map_edge",
        c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
        844
    );
    let map_entry = map_edge.to();
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_optional::<i32, i32>(c"static_cast<int>(expected_instance_type)".p(), c"GetIntEdge(map_entry, \"instance_type\")".p(), Ptr::to(&mut (expected_instance_type as i32)), Ptr::to(&mut get_int_edge(map_entry, c"instance_type".p()))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                    847,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    let instance_type_name_edge = get_named_edge(map_entry, c"instance_type_name".p());
    assert_ne!(
        Ptr::to(&mut Ptr::null()),
        instance_type_name_edge.p(),
        HeapGraphEdge,
        c"instance_type_name_edge",
        c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
        850
    );
    expect_streq!(
        expected_instance_type_name,
        instance_type_name_edge.to().name(),
        c"expected_instance_type_name",
        c"instance_type_name_edge->to()->name()",
        c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
        852
    );
    let scope_info_edge = get_named_edge(context_entry, c"scope_info".p());
    assert_ne!(
        Ptr::to(&mut Ptr::null()),
        scope_info_edge.p(),
        HeapGraphEdge,
        c"scope_info_edge",
        c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
        856
    );
    let scope_info_entry = scope_info_edge.to();
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_optional::<i32, i32>(c"static_cast<int>(expected_scope_type)".p(), c"GetIntEdge(scope_info_entry, \"scope_type\")".p(), Ptr::to(&mut (expected_scope_type as i32)), Ptr::to(&mut get_int_edge(scope_info_entry, c"scope_type".p()))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                    859,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    let scope_type_name_edge = get_named_edge(scope_info_entry, c"scope_type_name".p());
    assert_ne!(
        Ptr::to(&mut Ptr::null()),
        scope_type_name_edge.p(),
        HeapGraphEdge,
        c"scope_type_name_edge",
        c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
        862
    );
    expect_streq_2!(
        expected_scope_type_name,
        scope_type_name_edge.to().name(),
        c"expected_scope_type_name",
        c"scope_type_name_edge->to()->name()",
        c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
        863
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestFunctionContextVariablesTest {
    pub base: HeapSnapshotTest,
}

rt::derives!(HeapSnapshotTestFunctionContextVariablesTest, base: HeapSnapshotTest);

impl HeapSnapshotTestFunctionContextVariablesTest {
    pub unsafe fn test_body(&self) {
        TestWithIsolate::run_js(self, c"function factory() {\n  let func_var = { name: 'function_scope_object' };\n  return function closure() { return func_var; };\n}\nglobalThis.f = factory();".p());
        let snapshot = self.take_heap_snapshot();
        let func_context_entry = get_closure_context(snapshot, c"closure".p());
        assert_context_type(
            func_context_entry,
            instance_types::FUNCTION_CONTEXT_TYPE,
            c"FUNCTION_CONTEXT_TYPE".p(),
            ScopeType::FUNCTION_SCOPE,
            c"FUNCTION_SCOPE".p(),
        );
        let func_var_edge = get_named_edge(func_context_entry, c"func_var".p());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            func_var_edge.p(),
            HeapGraphEdge,
            c"func_var_edge",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            881
        );
        expect_eq_2!(
            Ptr::to(&mut HeapGraphEdgeType::ContextVariable),
            Ptr::to(&mut func_var_edge.type_()),
            HeapGraphEdgeType,
            HeapGraphEdgeType,
            c"HeapGraphEdge::kContextVariable",
            c"func_var_edge->type()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            882
        );
    }
}

pub static HEAP_SNAPSHOT_TEST_FUNCTION_CONTEXT_VARIABLES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_function_context_variables_test_test_info() {
    *HEAP_SNAPSHOT_TEST_FUNCTION_CONTEXT_VARIABLES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"FunctionContextVariables".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 866)).0), get_type_id_heap_snapshot_test(), SuiteApiResolver::<HeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 866), SuiteApiResolver::<HeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 866), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotTestFunctionContextVariablesTest>(TestFactoryImpl::<HeapSnapshotTestFunctionContextVariablesTest>::new_heap_snapshot_test_function_context_variables_test())).0).release().cast())
    };
}

impl HeapSnapshotTestFunctionContextVariablesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_TEST_FUNCTION_CONTEXT_VARIABLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotTestFunctionContextVariablesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestBlockContextVariablesTest {
    pub base: HeapSnapshotTest,
}

rt::derives!(HeapSnapshotTestBlockContextVariablesTest, base: HeapSnapshotTest);

impl HeapSnapshotTestBlockContextVariablesTest {
    pub unsafe fn test_body(&self) {
        TestWithIsolate::run_js(self, c"function factory() {\n  {\n    let block_var = { name: 'block_scope_object' };\n    return function closure() { return block_var; };\n  }\n}\nglobalThis.f = factory();".p());
        let snapshot = self.take_heap_snapshot();
        let block_context_entry = get_closure_context(snapshot, c"closure".p());
        assert_context_type(
            block_context_entry,
            instance_types::BLOCK_CONTEXT_TYPE,
            c"BLOCK_CONTEXT_TYPE".p(),
            ScopeType::BLOCK_SCOPE,
            c"BLOCK_SCOPE".p(),
        );
        let block_var_edge = get_named_edge(block_context_entry, c"block_var".p());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            block_var_edge.p(),
            HeapGraphEdge,
            c"block_var_edge",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            902
        );
        expect_eq_2!(
            Ptr::to(&mut HeapGraphEdgeType::ContextVariable),
            Ptr::to(&mut block_var_edge.type_()),
            HeapGraphEdgeType,
            HeapGraphEdgeType,
            c"HeapGraphEdge::kContextVariable",
            c"block_var_edge->type()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            903
        );
    }
}

pub static HEAP_SNAPSHOT_TEST_BLOCK_CONTEXT_VARIABLES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_block_context_variables_test_test_info() {
    *HEAP_SNAPSHOT_TEST_BLOCK_CONTEXT_VARIABLES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"BlockContextVariables".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 885)).0), get_type_id_heap_snapshot_test(), SuiteApiResolver::<HeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 885), SuiteApiResolver::<HeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 885), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotTestBlockContextVariablesTest>(TestFactoryImpl::<HeapSnapshotTestBlockContextVariablesTest>::new_heap_snapshot_test_block_context_variables_test())).0).release().cast())
    };
}

impl HeapSnapshotTestBlockContextVariablesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_TEST_BLOCK_CONTEXT_VARIABLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotTestBlockContextVariablesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestCatchContextVariablesTest {
    pub base: HeapSnapshotTest,
}

rt::derives!(HeapSnapshotTestCatchContextVariablesTest, base: HeapSnapshotTest);

impl HeapSnapshotTestCatchContextVariablesTest {
    pub unsafe fn test_body(&self) {
        TestWithIsolate::run_js(self, c"function factory() {\n  try {\n    throw { name: 'catch_scope_object' };\n  } catch (catch_var) {\n    return function closure() { return catch_var; };\n  }\n}\nglobalThis.f = factory();".p());
        let snapshot = self.take_heap_snapshot();
        let catch_context_entry = get_closure_context(snapshot, c"closure".p());
        assert_context_type(
            catch_context_entry,
            instance_types::CATCH_CONTEXT_TYPE,
            c"CATCH_CONTEXT_TYPE".p(),
            ScopeType::CATCH_SCOPE,
            c"CATCH_SCOPE".p(),
        );
        let catch_var_edge = get_named_edge(catch_context_entry, c"catch_var".p());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            catch_var_edge.p(),
            HeapGraphEdge,
            c"catch_var_edge",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            924
        );
        expect_eq_2!(
            Ptr::to(&mut HeapGraphEdgeType::ContextVariable),
            Ptr::to(&mut catch_var_edge.type_()),
            HeapGraphEdgeType,
            HeapGraphEdgeType,
            c"HeapGraphEdge::kContextVariable",
            c"catch_var_edge->type()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            925
        );
    }
}

pub static HEAP_SNAPSHOT_TEST_CATCH_CONTEXT_VARIABLES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_catch_context_variables_test_test_info() {
    *HEAP_SNAPSHOT_TEST_CATCH_CONTEXT_VARIABLES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"CatchContextVariables".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 906)).0), get_type_id_heap_snapshot_test(), SuiteApiResolver::<HeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 906), SuiteApiResolver::<HeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 906), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotTestCatchContextVariablesTest>(TestFactoryImpl::<HeapSnapshotTestCatchContextVariablesTest>::new_heap_snapshot_test_catch_context_variables_test())).0).release().cast())
    };
}

impl HeapSnapshotTestCatchContextVariablesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_TEST_CATCH_CONTEXT_VARIABLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotTestCatchContextVariablesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestSloppyEvalContextVariablesTest {
    pub base: HeapSnapshotTest,
}

rt::derives!(HeapSnapshotTestSloppyEvalContextVariablesTest, base: HeapSnapshotTest);

impl HeapSnapshotTestSloppyEvalContextVariablesTest {
    pub unsafe fn test_body(&self) {
        TestWithIsolate::run_js(self, c"function factory() {\n  return eval('let eval_var = { name: \"eval_scope_object\" }; function closure() { return eval_var; }; closure;');\n}\nglobalThis.f = factory();".p());
        let snapshot = self.take_heap_snapshot();
        let eval_context_entry = get_closure_context(snapshot, c"closure".p());
        assert_context_type(
            eval_context_entry,
            instance_types::EVAL_CONTEXT_TYPE,
            c"EVAL_CONTEXT_TYPE".p(),
            ScopeType::EVAL_SCOPE,
            c"EVAL_SCOPE".p(),
        );
        let eval_var_edge = get_named_edge(eval_context_entry, c"eval_var".p());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            eval_var_edge.p(),
            HeapGraphEdge,
            c"eval_var_edge",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            943
        );
        expect_eq_2!(
            Ptr::to(&mut HeapGraphEdgeType::ContextVariable),
            Ptr::to(&mut eval_var_edge.type_()),
            HeapGraphEdgeType,
            HeapGraphEdgeType,
            c"HeapGraphEdge::kContextVariable",
            c"eval_var_edge->type()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            944
        );
    }
}

pub static HEAP_SNAPSHOT_TEST_SLOPPY_EVAL_CONTEXT_VARIABLES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_sloppy_eval_context_variables_test_test_info() {
    *HEAP_SNAPSHOT_TEST_SLOPPY_EVAL_CONTEXT_VARIABLES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"SloppyEvalContextVariables".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 928)).0), get_type_id_heap_snapshot_test(), SuiteApiResolver::<HeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 928), SuiteApiResolver::<HeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 928), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotTestSloppyEvalContextVariablesTest>(TestFactoryImpl::<HeapSnapshotTestSloppyEvalContextVariablesTest>::new_heap_snapshot_test_sloppy_eval_context_variables_test())).0).release().cast())
    };
}

impl HeapSnapshotTestSloppyEvalContextVariablesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_TEST_SLOPPY_EVAL_CONTEXT_VARIABLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotTestSloppyEvalContextVariablesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestForOfLoopBlockContextVariablesTest {
    pub base: HeapSnapshotTest,
}

rt::derives!(HeapSnapshotTestForOfLoopBlockContextVariablesTest, base: HeapSnapshotTest);

impl HeapSnapshotTestForOfLoopBlockContextVariablesTest {
    pub unsafe fn test_body(&self) {
        TestWithIsolate::run_js(self, c"function factory() {\n  const closures = [];\n  for (let item of [{ name: 'item_1' }, { name: 'item_2' }]) {\n    closures.push(function closure() { return item; });\n  }\n  return closures;\n}\nglobalThis.closures = factory();".p());
        let snapshot = self.take_heap_snapshot();
        let block_context_entry = get_closure_context(snapshot, c"closure".p());
        assert_context_type(
            block_context_entry,
            instance_types::BLOCK_CONTEXT_TYPE,
            c"BLOCK_CONTEXT_TYPE".p(),
            ScopeType::BLOCK_SCOPE,
            c"BLOCK_SCOPE".p(),
        );
        let item_var_edge = get_named_edge(block_context_entry, c"item".p());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            item_var_edge.p(),
            HeapGraphEdge,
            c"item_var_edge",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            965
        );
        expect_eq_2!(
            Ptr::to(&mut HeapGraphEdgeType::ContextVariable),
            Ptr::to(&mut item_var_edge.type_()),
            HeapGraphEdgeType,
            HeapGraphEdgeType,
            c"HeapGraphEdge::kContextVariable",
            c"item_var_edge->type()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            966
        );
    }
}

pub static HEAP_SNAPSHOT_TEST_FOR_OF_LOOP_BLOCK_CONTEXT_VARIABLES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_for_of_loop_block_context_variables_test_test_info() {
    *HEAP_SNAPSHOT_TEST_FOR_OF_LOOP_BLOCK_CONTEXT_VARIABLES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"ForOfLoopBlockContextVariables".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 947)).0), get_type_id_heap_snapshot_test(), SuiteApiResolver::<HeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 947), SuiteApiResolver::<HeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 947), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotTestForOfLoopBlockContextVariablesTest>(TestFactoryImpl::<HeapSnapshotTestForOfLoopBlockContextVariablesTest>::new_heap_snapshot_test_for_of_loop_block_context_variables_test())).0).release().cast())
    };
}

impl HeapSnapshotTestForOfLoopBlockContextVariablesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_TEST_FOR_OF_LOOP_BLOCK_CONTEXT_VARIABLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotTestForOfLoopBlockContextVariablesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestNativeContextGlobalVariableTest {
    pub base: HeapSnapshotTest,
}

rt::derives!(HeapSnapshotTestNativeContextGlobalVariableTest, base: HeapSnapshotTest);

impl HeapSnapshotTestNativeContextGlobalVariableTest {
    pub unsafe fn test_body(&self) {
        TestWithIsolate::run_js(self, c"var global_var = { name: 'global_var_object' };".p());
        let snapshot = self.take_heap_snapshot();
        let native_context_entry =
            get_entry_by_name(snapshot, c"system / NativeContext".p(), optional_2::from_value(HeapEntryType::Native));
        assert_context_type(
            native_context_entry,
            instance_types::NATIVE_CONTEXT_TYPE,
            c"NATIVE_CONTEXT_TYPE".p(),
            ScopeType::SCRIPT_SCOPE,
            c"SCRIPT_SCOPE".p(),
        );
        let global_obj_edge = get_named_edge(native_context_entry, c"global_object".p());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            global_obj_edge.p(),
            HeapGraphEdge,
            c"global_obj_edge",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            980
        );
        let global_obj_entry = global_obj_edge.to();
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            global_obj_entry.p(),
            HeapEntry,
            c"global_obj_entry",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            982
        );
        let global_var_edge = get_named_edge(global_obj_entry, c"global_var".p());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            global_var_edge.p(),
            HeapGraphEdge,
            c"global_var_edge",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            986
        );
        expect_eq_2!(
            Ptr::to(&mut HeapGraphEdgeType::Property),
            Ptr::to(&mut global_var_edge.type_()),
            HeapGraphEdgeType,
            HeapGraphEdgeType,
            c"HeapGraphEdge::kProperty",
            c"global_var_edge->type()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            987
        );
    }
}

pub static HEAP_SNAPSHOT_TEST_NATIVE_CONTEXT_GLOBAL_VARIABLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_native_context_global_variable_test_test_info() {
    *HEAP_SNAPSHOT_TEST_NATIVE_CONTEXT_GLOBAL_VARIABLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"NativeContextGlobalVariable".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 969)).0), get_type_id_heap_snapshot_test(), SuiteApiResolver::<HeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 969), SuiteApiResolver::<HeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 969), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotTestNativeContextGlobalVariableTest>(TestFactoryImpl::<HeapSnapshotTestNativeContextGlobalVariableTest>::new_heap_snapshot_test_native_context_global_variable_test())).0).release().cast())
    };
}

impl HeapSnapshotTestNativeContextGlobalVariableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_TEST_NATIVE_CONTEXT_GLOBAL_VARIABLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotTestNativeContextGlobalVariableTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestScriptContextVariablesTest {
    pub base: HeapSnapshotTest,
}

rt::derives!(HeapSnapshotTestScriptContextVariablesTest, base: HeapSnapshotTest);

impl HeapSnapshotTestScriptContextVariablesTest {
    pub unsafe fn test_body(&self) {
        TestWithIsolate::run_js(self, c"let script_let_var = { name: 'script_let_object' };\nconst script_const_var = { name: 'script_const_object' };\nglobalThis.closure = function closure() {\n  return [script_let_var, script_const_var];\n};".p());
        let snapshot = self.take_heap_snapshot();
        let script_context_entry = get_closure_context(snapshot, c"closure".p());
        assert_context_type(
            script_context_entry,
            instance_types::SCRIPT_CONTEXT_TYPE,
            c"SCRIPT_CONTEXT_TYPE".p(),
            ScopeType::SCRIPT_SCOPE,
            c"SCRIPT_SCOPE".p(),
        );
        let let_var_edge = get_named_edge(script_context_entry, c"script_let_var".p());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            let_var_edge.p(),
            HeapGraphEdge,
            c"let_var_edge",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            1006
        );
        expect_eq!(
            Ptr::to(&mut HeapGraphEdgeType::ContextVariable),
            Ptr::to(&mut let_var_edge.type_()),
            HeapGraphEdgeType,
            HeapGraphEdgeType,
            c"HeapGraphEdge::kContextVariable",
            c"let_var_edge->type()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            1007
        );
        let const_var_edge = get_named_edge(script_context_entry, c"script_const_var".p());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            const_var_edge.p(),
            HeapGraphEdge,
            c"const_var_edge",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            1011
        );
        expect_eq!(
            Ptr::to(&mut HeapGraphEdgeType::ContextVariable),
            Ptr::to(&mut const_var_edge.type_()),
            HeapGraphEdgeType,
            HeapGraphEdgeType,
            c"HeapGraphEdge::kContextVariable",
            c"const_var_edge->type()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            1012
        );
        let previous_edge = get_named_edge(script_context_entry, c"previous".p());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            previous_edge.p(),
            HeapGraphEdge,
            c"previous_edge",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            1016
        );
        let native_context_entry = previous_edge.to();
        assert_context_type(
            native_context_entry,
            instance_types::NATIVE_CONTEXT_TYPE,
            c"NATIVE_CONTEXT_TYPE".p(),
            ScopeType::SCRIPT_SCOPE,
            c"SCRIPT_SCOPE".p(),
        );
    }
}

pub static HEAP_SNAPSHOT_TEST_SCRIPT_CONTEXT_VARIABLES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_script_context_variables_test_test_info() {
    *HEAP_SNAPSHOT_TEST_SCRIPT_CONTEXT_VARIABLES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"ScriptContextVariables".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 990)).0), get_type_id_heap_snapshot_test(), SuiteApiResolver::<HeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 990), SuiteApiResolver::<HeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 990), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotTestScriptContextVariablesTest>(TestFactoryImpl::<HeapSnapshotTestScriptContextVariablesTest>::new_heap_snapshot_test_script_context_variables_test())).0).release().cast())
    };
}

impl HeapSnapshotTestScriptContextVariablesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_TEST_SCRIPT_CONTEXT_VARIABLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotTestScriptContextVariablesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestScriptSourceStringsUntruncatedTest {
    pub base: HeapSnapshotTest,
}

rt::derives!(HeapSnapshotTestScriptSourceStringsUntruncatedTest, base: HeapSnapshotTest);

impl HeapSnapshotTestScriptSourceStringsUntruncatedTest {
    pub unsafe fn test_body(&self) {
        let mut script_source = rt::room!(string);
        {
            rt::scoped!(string, t = string::with_n(1500, b'x' as i8, rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = add_str(c"function very_long_function_name() { /* ".p(), t.p()));
            add_string(script_source.p(), t_2, c" */ return 42; }".p());
        }
        let _script_source = rt::guard(script_source.p());
        TestWithIsolate::run_js(self, script_source.c_str());
        // Also test a dynamically constructed ConsString script source via eval.
        let mut eval_script_source = rt::room!(string);
        {
            rt::scoped!(string, t = string::with_n(1500, b'z' as i8, rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = add_str(c"function cons_script_func() { /* ".p(), t.p()));
            add_string(eval_script_source.p(), t_2, c" */ }".p());
        }
        let _eval_script_source = rt::guard(eval_script_source.p());
        TestWithIsolate::run_js(self, c"eval('function cons_script_func() { /* ' + 'z'.repeat(1500) + ' */ }');".p());
        rt::scoped!(string, regular_content = string::with_n(1500, b'y' as i8, rt::zeroed!(allocator<i8>)));
        {
            rt::object!(string, t = add_str_copy(c"globalThis.regular_long_string = '".p(), regular_content.p()));
            rt::object!(string, t_2 = add_string(t, c"';".p()));
            TestWithIsolate::run_js(self, t_2.c_str());
        }
        let snapshot = self.take_heap_snapshot();
        let script_source_entry =
            get_entry_by_name(snapshot, script_source.c_str(), optional_2::from_value(HeapEntryType::String));
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            script_source_entry.p(),
            HeapEntry,
            c"script_source_entry",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            1042
        );
        expect_streq!(
            script_source.c_str(),
            script_source_entry.name(),
            c"script_source.c_str()",
            c"script_source_entry->name()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            1043
        );
        // Truncated flag should not be present on script source entry.
        let script_truncated = get_bool_edge(script_source_entry, c"truncated".p());
        expect_false!(
            script_truncated.has_value(),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"script_truncated.has_value()",
            1048
        );
        // ConsString script source should also not be truncated.
        let eval_source_entry =
            get_entry_by_name(snapshot, eval_script_source.c_str(), optional_2::from_value(HeapEntryType::String));
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            eval_source_entry.p(),
            HeapEntry,
            c"eval_source_entry",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            1053
        );
        expect_streq!(
            eval_script_source.c_str(),
            eval_source_entry.name(),
            c"eval_script_source.c_str()",
            c"eval_source_entry->name()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            1054
        );
        let eval_script_truncated = get_bool_edge(eval_source_entry, c"truncated".p());
        expect_false!(
            eval_script_truncated.has_value(),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"eval_script_truncated.has_value()",
            1057
        );
        // Regular long string should be truncated to 1024 characters.
        rt::object!(string, mut expected_truncated_regular = regular_content.substr(0, 1024));
        let regular_string_entry = get_entry_by_name(
            snapshot,
            expected_truncated_regular.c_str(),
            optional_2::from_value(HeapEntryType::String),
        );
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            regular_string_entry.p(),
            HeapEntry,
            c"regular_string_entry",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            1063
        );
        let regular_truncated = get_bool_edge(regular_string_entry, c"truncated".p());
        assert_true!(
            regular_truncated.has_value(),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"regular_truncated.has_value()",
            1067
        );
        expect_true_2!(
            *regular_truncated.value_mut(),
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            c"regular_truncated.value()",
            1068
        );
    }
}

pub static HEAP_SNAPSHOT_TEST_SCRIPT_SOURCE_STRINGS_UNTRUNCATED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_script_source_strings_untruncated_test_test_info() {
    *HEAP_SNAPSHOT_TEST_SCRIPT_SOURCE_STRINGS_UNTRUNCATED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"ScriptSourceStringsUntruncated".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1022)).0), get_type_id_heap_snapshot_test(), SuiteApiResolver::<HeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 1022), SuiteApiResolver::<HeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 1022), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotTestScriptSourceStringsUntruncatedTest>(TestFactoryImpl::<HeapSnapshotTestScriptSourceStringsUntruncatedTest>::new_heap_snapshot_test_script_source_strings_untruncated_test())).0).release().cast())
    };
}

impl HeapSnapshotTestScriptSourceStringsUntruncatedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_TEST_SCRIPT_SOURCE_STRINGS_UNTRUNCATED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotTestScriptSourceStringsUntruncatedTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTestWasmStructAndCustomMapReferencesTest {
    pub base: HeapSnapshotTest,
}

rt::derives!(HeapSnapshotTestWasmStructAndCustomMapReferencesTest, base: HeapSnapshotTest);

impl HeapSnapshotTestWasmStructAndCustomMapReferencesTest {
    pub unsafe fn test_body(&self) {
        rt::object!(merged_descriptors = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_merged_descriptors.p(), true));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        let factory = TestWithIsolate::i_isolate(self).factory();
        rt::object!(module = WasmModule::construct());
        // Type 0: regular struct (described by Type 1) with an i32 and an externref.
        let struct_builder = BuilderImpl::<StructType, ValueType, WasmModuleSignatureStorage>::new(
            module.signature_storage.p(),
            2,
            false,
            SharedFlag::new(false),
        );
        struct_builder.add_field(WASM_I32.to_value_type(), false, 0);
        struct_builder.add_field(WASM_EXTERN_REF.to_value_type(), false, 0);
        let struct_type = struct_builder.build(ComputeOffsets::ComputeOffsets);
        let mut struct_def = TypeDefinition::with_type(struct_type, NO_SUPER_TYPE, false, SharedFlag::new(false));
        struct_def.descriptor = ModuleTypeIndex { base: TypeIndex { index: 1 } };
        module.add_type_for_testing(struct_def);
        // Type 1: descriptor struct (describes Type 0) with an i64 and an externref.
        let desc_builder = BuilderImpl::<StructType, ValueType, WasmModuleSignatureStorage>::new(
            module.signature_storage.p(),
            2,
            true,
            SharedFlag::new(false),
        );
        desc_builder.add_field(WASM_I64.to_value_type(), false, 0);
        desc_builder.add_field(WASM_EXTERN_REF.to_value_type(), false, 0);
        let desc_type = desc_builder.build(ComputeOffsets::ComputeOffsets);
        let mut desc_def = TypeDefinition::with_type(desc_type, NO_SUPER_TYPE, false, SharedFlag::new(false));
        desc_def.describes = ModuleTypeIndex { base: TypeIndex { index: 0 } };
        module.add_type_for_testing(desc_def);
        get_type_canonicalizer().add_recursive_group_wasm_module(module, 2);
        let struct_canon_index = module.canonical_type_id(ModuleTypeIndex { base: TypeIndex { index: 0 } });
        let desc_canon_index = module.canonical_type_id(ModuleTypeIndex { base: TypeIndex { index: 1 } });
        let struct_map = create_struct_map(
            TestWithIsolate::i_isolate(self),
            struct_canon_index,
            DirectHandle::new(),
            0,
            DirectHandle::new(),
        );
        let desc_map = create_struct_map(
            TestWithIsolate::i_isolate(self),
            desc_canon_index,
            DirectHandle::new(),
            0,
            DirectHandle::new(),
        );
        let struct_ref_target = factory.new_js_object_with_null_proto();
        let desc_ref_target = factory.new_js_object_with_null_proto();
        let custom_map = factory.new_wasm_custom_map_uninitialized(
            desc_type,
            struct_canon_index,
            WasmStruct::size(struct_type),
            instance_types::WASM_STRUCT_TYPE,
            struct_map,
            1,
            desc_map,
        );
        write_unaligned_value::<isize>(custom_map.raw_field_address(desc_type.field_offset(0) as i32), 9876543210);
        let ref_offset = WasmCustomMap::HEADER_SIZE.wrapping_add(desc_type.field_offset(1) as i32);
        <TaggedField<Object>>::store_i32(
            custom_map.deref().base,
            ref_offset,
            TaggedObject::from_tagged_impl(desc_ref_target.deref().base.base),
        );
        WriteBarrier::for_value(
            custom_map.deref().base,
            custom_map.raw_maybe_weak_field(ref_offset),
            desc_ref_target.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let mut struct_fields = rt::room!([WasmValue; 2]);
        struct_fields.p().cast::<WasmValue>().construct_from_i32(42);
        struct_fields.p().cast::<WasmValue>().add(1).construct_with_ref(
            DirectHandle::from_handle_js_object(struct_ref_target),
            CanonicalValueType { base: WASM_EXTERN_REF.base.base },
        );
        let wasm_struct = factory.new_wasm_struct(
            struct_type,
            struct_fields.p().cast(),
            <DirectHandle<Map>>::from_handle_wasm_custom_map(custom_map),
        );
        let snapshot = self.take_heap_snapshot();
        // Verify WasmStruct entry and its field edges.
        let struct_entry =
            get_entry_for_heap_object(TestWithIsolate::i_isolate(self), snapshot, wasm_struct.deref().base);
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            struct_entry.p(),
            HeapEntry,
            c"struct_entry",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            1142
        );
        let struct_field0 = get_named_edge(struct_entry, c"$field0".p());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            struct_field0.p(),
            HeapGraphEdge,
            c"struct_field0",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            1145
        );
        expect_eq!(
            Ptr::to(&mut HeapGraphEdgeType::Internal),
            Ptr::to(&mut struct_field0.type_()),
            HeapGraphEdgeType,
            HeapGraphEdgeType,
            c"HeapGraphEdge::kInternal",
            c"struct_field0->type()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            1146
        );
        expect_eq!(
            Ptr::to(&mut HeapEntryType::String),
            Ptr::to(&mut struct_field0.to().type_()),
            HeapEntryType,
            HeapEntryType,
            c"HeapEntry::kString",
            c"struct_field0->to()->type()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            1147
        );
        expect_streq!(
            c"42".p(),
            struct_field0.to().name(),
            c"\"42\"",
            c"struct_field0->to()->name()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            1148
        );
        let struct_ref_entry =
            get_entry_for_heap_object(TestWithIsolate::i_isolate(self), snapshot, struct_ref_target.deref().base);
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            struct_ref_entry.p(),
            HeapEntry,
            c"struct_ref_entry",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            1152
        );
        let struct_field1 = get_named_edge(struct_entry, c"$field1".p());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            struct_field1.p(),
            HeapGraphEdge,
            c"struct_field1",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            1154
        );
        expect_eq!(
            Ptr::to(&mut HeapGraphEdgeType::Property),
            Ptr::to(&mut struct_field1.type_()),
            HeapGraphEdgeType,
            HeapGraphEdgeType,
            c"HeapGraphEdge::kProperty",
            c"struct_field1->type()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            1155
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<HeapEntry>, Ptr<HeapEntry>, ()>(c"struct_ref_entry".p(), c"struct_field1->to()".p(), struct_ref_entry.p(), Ptr::to(&mut struct_field1.to())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                        1156,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Verify WasmCustomMap entry and its field edges.
        let custom_map_entry =
            get_entry_for_heap_object(TestWithIsolate::i_isolate(self), snapshot, custom_map.deref().base);
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            custom_map_entry.p(),
            HeapEntry,
            c"custom_map_entry",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            1161
        );
        let desc_field0 = get_named_edge(custom_map_entry, c"$field0".p());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            desc_field0.p(),
            HeapGraphEdge,
            c"desc_field0",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            1164
        );
        expect_eq!(
            Ptr::to(&mut HeapGraphEdgeType::Internal),
            Ptr::to(&mut desc_field0.type_()),
            HeapGraphEdgeType,
            HeapGraphEdgeType,
            c"HeapGraphEdge::kInternal",
            c"desc_field0->type()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            1165
        );
        expect_eq!(
            Ptr::to(&mut HeapEntryType::String),
            Ptr::to(&mut desc_field0.to().type_()),
            HeapEntryType,
            HeapEntryType,
            c"HeapEntry::kString",
            c"desc_field0->to()->type()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            1166
        );
        expect_streq!(
            c"9876543210".p(),
            desc_field0.to().name(),
            c"\"9876543210\"",
            c"desc_field0->to()->name()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            1167
        );
        let desc_ref_entry =
            get_entry_for_heap_object(TestWithIsolate::i_isolate(self), snapshot, desc_ref_target.deref().base);
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            desc_ref_entry.p(),
            HeapEntry,
            c"desc_ref_entry",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            1171
        );
        let desc_field1 = get_named_edge(custom_map_entry, c"$field1".p());
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            desc_field1.p(),
            HeapGraphEdge,
            c"desc_field1",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            1173
        );
        expect_eq!(
            Ptr::to(&mut HeapGraphEdgeType::Property),
            Ptr::to(&mut desc_field1.type_()),
            HeapGraphEdgeType,
            HeapGraphEdgeType,
            c"HeapGraphEdge::kProperty",
            c"desc_field1->type()",
            c"../../test/unittests/profiler/heap-snapshot-unittest.cc",
            1174
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<HeapEntry>, Ptr<HeapEntry>, ()>(c"desc_ref_entry".p(), c"desc_field1->to()".p(), desc_ref_entry.p(), Ptr::to(&mut desc_field1.to())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(),
                    1175,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static HEAP_SNAPSHOT_TEST_WASM_STRUCT_AND_CUSTOM_MAP_REFERENCES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_heap_snapshot_test_wasm_struct_and_custom_map_references_test_test_info() {
    *HEAP_SNAPSHOT_TEST_WASM_STRUCT_AND_CUSTOM_MAP_REFERENCES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapSnapshotTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmStructAndCustomMapReferences".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1072)).0), get_type_id_heap_snapshot_test(), SuiteApiResolver::<HeapSnapshotTest>::get_set_up_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 1072), SuiteApiResolver::<HeapSnapshotTest>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/heap-snapshot-unittest.cc".p(), 1072), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapSnapshotTestWasmStructAndCustomMapReferencesTest>(TestFactoryImpl::<HeapSnapshotTestWasmStructAndCustomMapReferencesTest>::new_heap_snapshot_test_wasm_struct_and_custom_map_references_test())).0).release().cast())
    };
}

impl HeapSnapshotTestWasmStructAndCustomMapReferencesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapSnapshotTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_SNAPSHOT_TEST_WASM_STRUCT_AND_CUSTOM_MAP_REFERENCES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapSnapshotTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapSnapshotTestWasmStructAndCustomMapReferencesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
