// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/maglev/node-type-unittest.cc

use std::ptr;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrMaglevTestCombinationsOfCombinedNodeTypesAreAllowedTest,
    UniquePtrMaglevTestConstantNodeTypeApproximationIsConsistentTest, UniquePtrMaglevTestEmptyTypeIsAnythingTest,
    UniquePtrMaglevTestNodeTypeApproximationIsConsistentTest, UniquePtrMaglevTestNodeTypeIntersectIsConsistentTest,
    UniquePtrMaglevTestNodeTypeMissingEntriesExistTest, UniquePtrMaglevTestNodeTypeSmokeTestsTest,
    UniquePtrMaglevTestNodeTypeUnionIsConsistentTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::unordered_set::UnorderedSetNodeType;
use crate::src::base::logging::{check, check_eq, check_implies};
use crate::src::common::globals::PtrComprCageBase;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::js_heap_broker::make_ref;
use crate::src::maglev::maglev_node_type::{
    NodeType, NodeTypeIsVariant, empty_node_type, intersect_type, is_empty_node_type, is_instance_of_node_type,
    node_type, node_type_is, node_type_is_never_standalone, static_type_for_constant, static_type_for_map, union_type,
};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{HeapObject, is_map};
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::roots::roots::{RootIndex, inc};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_maglev_test;
use crate::test_::unittests::maglev::maglev_test::MaglevTest;
use crate::test_::unittests::test_utils::TestWithNativeContext;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub static ALL_NODE_TYPES_VALUE: rt::Const<[NodeType; 38]> = rt::Const::new([
    node_type::SMI,
    node_type::HEAP_NUMBER,
    node_type::NULL,
    node_type::UNDEFINED,
    node_type::BOOLEAN,
    node_type::SYMBOL,
    node_type::INTERNALIZED_STRING,
    node_type::OTHER_STRING,
    node_type::CONTEXT,
    node_type::STRING_WRAPPER,
    node_type::JS_ARRAY,
    node_type::JS_FUNCTION,
    node_type::OTHER_CALLABLE,
    node_type::JS_DATA_VIEW,
    node_type::JS_GENERATOR_OBJECT,
    node_type::OTHER_HEAP_OBJECT,
    node_type::OTHER_JS_RECEIVER,
    node_type::BIGINT,
    node_type::UNKNOWN,
    node_type::NONE,
    node_type::CALLABLE,
    node_type::NULL_OR_UNDEFINED,
    node_type::ODDBALL,
    node_type::NUMBER,
    node_type::NUMERIC,
    node_type::NUMBER_OR_BOOLEAN,
    node_type::NUMBER_OR_UNDEFINED,
    node_type::NUMBER_OR_ODDBALL,
    node_type::STRING,
    node_type::STRING_OR_STRING_WRAPPER,
    node_type::STRING_OR_ODDBALL,
    node_type::NAME,
    node_type::JS_PRIMITIVE,
    node_type::JS_RECEIVER,
    node_type::JS_RECEIVER_OR_NULL,
    node_type::JS_RECEIVER_OR_NULL_OR_UNDEFINED,
    node_type::NOT_UNDETECTABLE,
    node_type::ANY_HEAP_OBJECT,
]);

pub static ALL_NODE_TYPES: rt::Global<initializer_list<u32>> =
    rt::Global::new(initializer_list::<u32>::of(ALL_NODE_TYPES_VALUE.p().raw()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTestNodeTypeSmokeTestsTest {
    pub base: MaglevTest,
}

rt::derives!(MaglevTestNodeTypeSmokeTestsTest, base: MaglevTest);

impl MaglevTestNodeTypeSmokeTestsTest {
    pub unsafe fn test_body(&self) {
        // A couple of quick sanity checks that the type inference works.
        check!(
            node_type_is(node_type::NUMBER_OR_BOOLEAN, node_type::NUMBER_OR_ODDBALL, NodeTypeIsVariant::AllowNone),
            c"NodeTypeIs(NodeType::kNumberOrBoolean, NodeType::kNumberOrOddball)"
        );
        check!(
            !node_type_is(node_type::NUMBER_OR_ODDBALL, node_type::NUMBER_OR_BOOLEAN, NodeTypeIsVariant::AllowNone),
            c"!NodeTypeIs(NodeType::kNumberOrOddball, NodeType::kNumberOrBoolean)"
        );
        check_eq!(
            intersect_type(node_type::NUMBER_OR_BOOLEAN, node_type::NUMBER_OR_ODDBALL),
            node_type::NUMBER_OR_BOOLEAN,
            c"IntersectType(NodeType::kNumberOrBoolean, NodeType::kNumberOrOddball) == NodeType::kNumberOrBoolean"
        );
        check_eq!(
            union_type(node_type::NUMBER_OR_BOOLEAN, node_type::NUMBER_OR_ODDBALL),
            node_type::NUMBER_OR_ODDBALL,
            c"UnionType(NodeType::kNumberOrBoolean, NodeType::kNumberOrOddball) == NodeType::kNumberOrOddball"
        );
        check!(
            !node_type_is(node_type::STRING_WRAPPER, node_type::NAME, NodeTypeIsVariant::AllowNone),
            c"!NodeTypeIs(NodeType::kStringWrapper, NodeType::kName)"
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MaglevTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"NodeTypeSmokeTests".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/maglev/node-type-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    20,
                ))
                .0,
            ),
            get_type_id_maglev_test(),
            SuiteApiResolver::<MaglevTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/node-type-unittest.cc".p(),
                20,
            ),
            SuiteApiResolver::<MaglevTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/node-type-unittest.cc".p(),
                20,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMaglevTestNodeTypeSmokeTestsTest>(
                    TestFactoryImpl::<MaglevTestNodeTypeSmokeTestsTest>::new_maglev_test_node_type_smoke_tests_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MaglevTestNodeTypeSmokeTestsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MAGLEV_TEST_NODE_TYPE_SMOKE_TESTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTestNodeTypeSmokeTestsTestVtable {
    pub destroy: unsafe fn(*mut MaglevTestNodeTypeSmokeTestsTest),
    pub delete: unsafe fn(*mut MaglevTestNodeTypeSmokeTestsTest),
    pub set_up: unsafe fn(*mut MaglevTestNodeTypeSmokeTestsTest),
    pub tear_down: unsafe fn(*mut MaglevTestNodeTypeSmokeTestsTest),
    pub test_body: unsafe fn(*mut MaglevTestNodeTypeSmokeTestsTest),
    pub setup: unsafe fn(*mut MaglevTestNodeTypeSmokeTestsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_TEST_NODE_TYPE_SMOKE_TESTS_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevTestNodeTypeSmokeTestsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevTestNodeTypeSmokeTestsTestVtable {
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
pub struct MaglevTestEmptyTypeIsAnythingTest {
    pub base: MaglevTest,
}

rt::derives!(MaglevTestEmptyTypeIsAnythingTest, base: MaglevTest);

impl MaglevTestEmptyTypeIsAnythingTest {
    pub unsafe fn test_body(&self) {
        for a in rt::values(ALL_NODE_TYPES.p().begin(), ALL_NODE_TYPES.p().end()) {
            if node_type_is_never_standalone(a) {
                continue;
            }
            check!(
                node_type_is(empty_node_type(), a, NodeTypeIsVariant::AllowNone),
                c"NodeTypeIs(EmptyNodeType(), a, NodeTypeIsVariant::kAllowNone)"
            );
        }
    }
}

pub static MAGLEV_TEST_EMPTY_TYPE_IS_ANYTHING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_maglev_test_empty_type_is_anything_test_test_info() {
    *MAGLEV_TEST_EMPTY_TYPE_IS_ANYTHING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MaglevTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"EmptyTypeIsAnything".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/maglev/node-type-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    34,
                ))
                .0,
            ),
            get_type_id_maglev_test(),
            SuiteApiResolver::<MaglevTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/node-type-unittest.cc".p(),
                34,
            ),
            SuiteApiResolver::<MaglevTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/node-type-unittest.cc".p(),
                34,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMaglevTestEmptyTypeIsAnythingTest>(
                    TestFactoryImpl::<MaglevTestEmptyTypeIsAnythingTest>::new_maglev_test_empty_type_is_anything_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MaglevTestEmptyTypeIsAnythingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MAGLEV_TEST_EMPTY_TYPE_IS_ANYTHING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTestEmptyTypeIsAnythingTestVtable {
    pub destroy: unsafe fn(*mut MaglevTestEmptyTypeIsAnythingTest),
    pub delete: unsafe fn(*mut MaglevTestEmptyTypeIsAnythingTest),
    pub set_up: unsafe fn(*mut MaglevTestEmptyTypeIsAnythingTest),
    pub tear_down: unsafe fn(*mut MaglevTestEmptyTypeIsAnythingTest),
    pub test_body: unsafe fn(*mut MaglevTestEmptyTypeIsAnythingTest),
    pub setup: unsafe fn(*mut MaglevTestEmptyTypeIsAnythingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_TEST_EMPTY_TYPE_IS_ANYTHING_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevTestEmptyTypeIsAnythingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevTestEmptyTypeIsAnythingTestVtable {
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

/// Allow-list of types we have consciously omitted from the combined types since
/// they are not needed often.
pub static MISSING_ENTRIES: rt::Global<UnorderedSetNodeType> = rt::Global::zeroed();

pub unsafe fn start_missing_entries() {
    MISSING_ENTRIES.p().construct(initializer_list::of(&[
        intersect_type(node_type::NUMBER_OR_ODDBALL, node_type::ANY_HEAP_OBJECT),
        intersect_type(node_type::NUMBER_OR_BOOLEAN, node_type::ANY_HEAP_OBJECT),
    ]));
    rt::at_exit!(MISSING_ENTRIES.p());
}

/// The missing node types must be inhabited.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTestNodeTypeMissingEntriesExistTest {
    pub base: MaglevTest,
}

rt::derives!(MaglevTestNodeTypeMissingEntriesExistTest, base: MaglevTest);

impl MaglevTestNodeTypeMissingEntriesExistTest {
    pub unsafe fn test_body(&self) {
        let begin = MISSING_ENTRIES.p().begin_mut();
        let end = MISSING_ENTRIES.p().end_mut();
        while ne_hash_const_iterator(begin, end) {
            'next: {
                let missing = *begin.deref();
                if node_type_is_never_standalone(missing) {
                    break 'next;
                }
                check!(!is_empty_node_type(missing), c"!IsEmptyNodeType(missing)");
            }
            begin.inc();
        }
    }
}

pub static MAGLEV_TEST_NODE_TYPE_MISSING_ENTRIES_EXIST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_maglev_test_node_type_missing_entries_exist_test_test_info() {
    *MAGLEV_TEST_NODE_TYPE_MISSING_ENTRIES_EXIST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevTest".p(), rt::zeroed!(allocator<i8>))).0), c"NodeTypeMissingEntriesExist".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/node-type-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 51)).0), get_type_id_maglev_test(), SuiteApiResolver::<MaglevTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/node-type-unittest.cc".p(), 51), SuiteApiResolver::<MaglevTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/node-type-unittest.cc".p(), 51), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevTestNodeTypeMissingEntriesExistTest>(TestFactoryImpl::<MaglevTestNodeTypeMissingEntriesExistTest>::new_maglev_test_node_type_missing_entries_exist_test())).0).release().cast())
    };
}

impl MaglevTestNodeTypeMissingEntriesExistTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_TEST_NODE_TYPE_MISSING_ENTRIES_EXIST_TEST_VTABLE));
        // The missing node types must be inhabited.
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTestNodeTypeMissingEntriesExistTestVtable {
    pub destroy: unsafe fn(*mut MaglevTestNodeTypeMissingEntriesExistTest),
    pub delete: unsafe fn(*mut MaglevTestNodeTypeMissingEntriesExistTest),
    pub set_up: unsafe fn(*mut MaglevTestNodeTypeMissingEntriesExistTest),
    pub tear_down: unsafe fn(*mut MaglevTestNodeTypeMissingEntriesExistTest),
    pub test_body: unsafe fn(*mut MaglevTestNodeTypeMissingEntriesExistTest),
    pub setup: unsafe fn(*mut MaglevTestNodeTypeMissingEntriesExistTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_TEST_NODE_TYPE_MISSING_ENTRIES_EXIST_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevTestNodeTypeMissingEntriesExistTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevTestNodeTypeMissingEntriesExistTestVtable {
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

/// Ensure static_type_for_constant is consistent with actual objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTestConstantNodeTypeApproximationIsConsistentTest {
    pub base: MaglevTest,
}

rt::derives!(MaglevTestConstantNodeTypeApproximationIsConsistentTest, base: MaglevTest);

impl MaglevTestConstantNodeTypeApproximationIsConsistentTest {
    pub unsafe fn test_body(&self) {
        let mut idx = RootIndex::FIRST_ROOT;
        while idx as u16 <= RootIndex::LAST_ROOT as u16 {
            'next: {
                if matches!(idx, RootIndex::WasmNull) {
                    break 'next;
                }
                let obj = TestWithNativeContext::isolate(self)
                    .roots_table()
                    .slot(idx)
                    .load_with_cage_base(PtrComprCageBase::from_isolate(TestWithNativeContext::isolate(self)));
                if obj.ptr() == NULL_ADDRESS || !obj.is_heap_object_strong() {
                    break 'next;
                }
                let ref_ = make_ref(self.broker(), cast::<HeapObject, Object, _, TaggedHeapObject>(obj));
                let t = static_type_for_constant(self.broker(), ref_.base);
                check!(!is_empty_node_type(t), c"!IsEmptyNodeType(t)");
                for a in rt::values(ALL_NODE_TYPES.p().begin(), ALL_NODE_TYPES.p().end()) {
                    if node_type_is_never_standalone(a) {
                        continue;
                    }
                    let is_instance = is_instance_of_node_type(ref_.map(self.broker()), a, self.broker());
                    let is_subtype = node_type_is(t, a, NodeTypeIsVariant::AllowNone);
                    check_implies!(is_subtype, is_instance, c"is_subtype implies is_instance");
                    check_implies!(!is_instance, !is_subtype, c"!is_instance implies !is_subtype");
                }
            }
            inc(idx.p());
        }
    }
}

pub static MAGLEV_TEST_CONSTANT_NODE_TYPE_APPROXIMATION_IS_CONSISTENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_test_constant_node_type_approximation_is_consistent_test_test_info() {
    *MAGLEV_TEST_CONSTANT_NODE_TYPE_APPROXIMATION_IS_CONSISTENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConstantNodeTypeApproximationIsConsistent".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/node-type-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 66)).0), get_type_id_maglev_test(), SuiteApiResolver::<MaglevTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/node-type-unittest.cc".p(), 66), SuiteApiResolver::<MaglevTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/node-type-unittest.cc".p(), 66), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevTestConstantNodeTypeApproximationIsConsistentTest>(TestFactoryImpl::<MaglevTestConstantNodeTypeApproximationIsConsistentTest>::new_maglev_test_constant_node_type_approximation_is_consistent_test())).0).release().cast())
    };
}

impl MaglevTestConstantNodeTypeApproximationIsConsistentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_TEST_CONSTANT_NODE_TYPE_APPROXIMATION_IS_CONSISTENT_TEST_VTABLE));
        // Ensure static_type_for_constant is consistent with actual objects.
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTestConstantNodeTypeApproximationIsConsistentTestVtable {
    pub destroy: unsafe fn(*mut MaglevTestConstantNodeTypeApproximationIsConsistentTest),
    pub delete: unsafe fn(*mut MaglevTestConstantNodeTypeApproximationIsConsistentTest),
    pub set_up: unsafe fn(*mut MaglevTestConstantNodeTypeApproximationIsConsistentTest),
    pub tear_down: unsafe fn(*mut MaglevTestConstantNodeTypeApproximationIsConsistentTest),
    pub test_body: unsafe fn(*mut MaglevTestConstantNodeTypeApproximationIsConsistentTest),
    pub setup:
        unsafe fn(*mut MaglevTestConstantNodeTypeApproximationIsConsistentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_TEST_CONSTANT_NODE_TYPE_APPROXIMATION_IS_CONSISTENT_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevTestConstantNodeTypeApproximationIsConsistentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevTestConstantNodeTypeApproximationIsConsistentTestVtable {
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

/// Ensure static_type_for_map is consistent with actual maps.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTestNodeTypeApproximationIsConsistentTest {
    pub base: MaglevTest,
}

rt::derives!(MaglevTestNodeTypeApproximationIsConsistentTest, base: MaglevTest);

impl MaglevTestNodeTypeApproximationIsConsistentTest {
    pub unsafe fn test_body(&self) {
        let mut idx = RootIndex::FIRST_ROOT;
        while idx as u16 <= RootIndex::LAST_ROOT as u16 {
            'next: {
                if matches!(idx, RootIndex::WasmNull) {
                    break 'next;
                }
                let obj = TestWithNativeContext::isolate(self)
                    .roots_table()
                    .slot(idx)
                    .load_with_cage_base(PtrComprCageBase::from_isolate(TestWithNativeContext::isolate(self)));
                if obj.ptr() == NULL_ADDRESS || !is_map(obj) {
                    break 'next;
                }
                let map = cast::<Map, Object, _, Tagged<Map>>(obj);
                let map_ref = make_ref::<Map, _, MapRef>(self.broker(), map);
                for a in rt::values(ALL_NODE_TYPES.p().begin(), ALL_NODE_TYPES.p().end()) {
                    if node_type_is_never_standalone(a) {
                        continue;
                    }
                    let is_instance = is_instance_of_node_type(map_ref, a, self.broker());
                    let is_subtype =
                        node_type_is(static_type_for_map(map_ref, self.broker()), a, NodeTypeIsVariant::AllowNone);
                    check_implies!(is_subtype, is_instance, c"is_subtype implies is_instance");
                    check_implies!(!is_instance, !is_subtype, c"!is_instance implies !is_subtype");
                }
            }
            inc(idx.p());
        }
    }
}

pub static MAGLEV_TEST_NODE_TYPE_APPROXIMATION_IS_CONSISTENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_test_node_type_approximation_is_consistent_test_test_info() {
    *MAGLEV_TEST_NODE_TYPE_APPROXIMATION_IS_CONSISTENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevTest".p(), rt::zeroed!(allocator<i8>))).0), c"NodeTypeApproximationIsConsistent".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/node-type-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 85)).0), get_type_id_maglev_test(), SuiteApiResolver::<MaglevTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/node-type-unittest.cc".p(), 85), SuiteApiResolver::<MaglevTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/node-type-unittest.cc".p(), 85), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevTestNodeTypeApproximationIsConsistentTest>(TestFactoryImpl::<MaglevTestNodeTypeApproximationIsConsistentTest>::new_maglev_test_node_type_approximation_is_consistent_test())).0).release().cast())
    };
}

impl MaglevTestNodeTypeApproximationIsConsistentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_TEST_NODE_TYPE_APPROXIMATION_IS_CONSISTENT_TEST_VTABLE));
        // Ensure static_type_for_map is consistent with actual maps.
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTestNodeTypeApproximationIsConsistentTestVtable {
    pub destroy: unsafe fn(*mut MaglevTestNodeTypeApproximationIsConsistentTest),
    pub delete: unsafe fn(*mut MaglevTestNodeTypeApproximationIsConsistentTest),
    pub set_up: unsafe fn(*mut MaglevTestNodeTypeApproximationIsConsistentTest),
    pub tear_down: unsafe fn(*mut MaglevTestNodeTypeApproximationIsConsistentTest),
    pub test_body: unsafe fn(*mut MaglevTestNodeTypeApproximationIsConsistentTest),
    pub setup: unsafe fn(*mut MaglevTestNodeTypeApproximationIsConsistentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_TEST_NODE_TYPE_APPROXIMATION_IS_CONSISTENT_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevTestNodeTypeApproximationIsConsistentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevTestNodeTypeApproximationIsConsistentTestVtable {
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

/// Ensure intersect_type is consistent with actual maps.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTestNodeTypeIntersectIsConsistentTest {
    pub base: MaglevTest,
}

rt::derives!(MaglevTestNodeTypeIntersectIsConsistentTest, base: MaglevTest);

impl MaglevTestNodeTypeIntersectIsConsistentTest {
    pub unsafe fn test_body(&self) {
        let mut idx = RootIndex::FIRST_ROOT;
        while idx as u16 <= RootIndex::LAST_ROOT as u16 {
            'next: {
                if matches!(idx, RootIndex::WasmNull) {
                    break 'next;
                }
                let obj = TestWithNativeContext::isolate(self)
                    .roots_table()
                    .slot(idx)
                    .load_with_cage_base(PtrComprCageBase::from_isolate(TestWithNativeContext::isolate(self)));
                if obj.ptr() == NULL_ADDRESS || !is_map(obj) {
                    break 'next;
                }
                let map = cast::<Map, Object, _, Tagged<Map>>(obj);
                let map_ref = make_ref::<Map, _, MapRef>(self.broker(), map);
                for a in rt::values(ALL_NODE_TYPES.p().begin(), ALL_NODE_TYPES.p().end()) {
                    if node_type_is_never_standalone(a) {
                        continue;
                    }
                    for b in rt::values(ALL_NODE_TYPES.p().begin(), ALL_NODE_TYPES.p().end()) {
                        if node_type_is_never_standalone(b) {
                            continue;
                        }
                        let combined_type = intersect_type(a, b);
                        let map_is_a = is_instance_of_node_type(map_ref, a, self.broker());
                        let map_is_b = is_instance_of_node_type(map_ref, b, self.broker());
                        let is_instance = is_instance_of_node_type(map_ref, combined_type, self.broker());
                        check_eq!(is_instance, map_is_a && map_is_b, c"is_instance == map_is_a && map_is_b");
                        rt::dcheck!(!is_empty_node_type(combined_type) || !is_instance);
                        rt::dcheck!(!is_instance || !is_empty_node_type(combined_type));
                    }
                }
            }
            inc(idx.p());
        }
    }
}

pub static MAGLEV_TEST_NODE_TYPE_INTERSECT_IS_CONSISTENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_maglev_test_node_type_intersect_is_consistent_test_test_info() {
    *MAGLEV_TEST_NODE_TYPE_INTERSECT_IS_CONSISTENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevTest".p(), rt::zeroed!(allocator<i8>))).0), c"NodeTypeIntersectIsConsistent".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/node-type-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 104)).0), get_type_id_maglev_test(), SuiteApiResolver::<MaglevTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/node-type-unittest.cc".p(), 104), SuiteApiResolver::<MaglevTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/node-type-unittest.cc".p(), 104), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevTestNodeTypeIntersectIsConsistentTest>(TestFactoryImpl::<MaglevTestNodeTypeIntersectIsConsistentTest>::new_maglev_test_node_type_intersect_is_consistent_test())).0).release().cast())
    };
}

impl MaglevTestNodeTypeIntersectIsConsistentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_TEST_NODE_TYPE_INTERSECT_IS_CONSISTENT_TEST_VTABLE));
        // Ensure intersect_type is consistent with actual maps.
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTestNodeTypeIntersectIsConsistentTestVtable {
    pub destroy: unsafe fn(*mut MaglevTestNodeTypeIntersectIsConsistentTest),
    pub delete: unsafe fn(*mut MaglevTestNodeTypeIntersectIsConsistentTest),
    pub set_up: unsafe fn(*mut MaglevTestNodeTypeIntersectIsConsistentTest),
    pub tear_down: unsafe fn(*mut MaglevTestNodeTypeIntersectIsConsistentTest),
    pub test_body: unsafe fn(*mut MaglevTestNodeTypeIntersectIsConsistentTest),
    pub setup: unsafe fn(*mut MaglevTestNodeTypeIntersectIsConsistentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_TEST_NODE_TYPE_INTERSECT_IS_CONSISTENT_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevTestNodeTypeIntersectIsConsistentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevTestNodeTypeIntersectIsConsistentTestVtable {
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

/// Ensure UnionType is consistent with actual maps.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTestNodeTypeUnionIsConsistentTest {
    pub base: MaglevTest,
}

rt::derives!(MaglevTestNodeTypeUnionIsConsistentTest, base: MaglevTest);

impl MaglevTestNodeTypeUnionIsConsistentTest {
    pub unsafe fn test_body(&self) {
        let mut idx = RootIndex::FIRST_ROOT;
        while idx as u16 <= RootIndex::LAST_ROOT as u16 {
            'next: {
                if matches!(idx, RootIndex::WasmNull) {
                    break 'next;
                }
                let obj = TestWithNativeContext::isolate(self)
                    .roots_table()
                    .slot(idx)
                    .load_with_cage_base(PtrComprCageBase::from_isolate(TestWithNativeContext::isolate(self)));
                if obj.ptr() == NULL_ADDRESS || !is_map(obj) {
                    break 'next;
                }
                let map = cast::<Map, Object, _, Tagged<Map>>(obj);
                let map_ref = make_ref::<Map, _, MapRef>(self.broker(), map);
                for a in rt::values(ALL_NODE_TYPES.p().begin(), ALL_NODE_TYPES.p().end()) {
                    if node_type_is_never_standalone(a) {
                        continue;
                    }
                    for b in rt::values(ALL_NODE_TYPES.p().begin(), ALL_NODE_TYPES.p().end()) {
                        if node_type_is_never_standalone(b) {
                            continue;
                        }
                        let join_type = union_type(a, b);
                        let map_is_a = is_instance_of_node_type(map_ref, a, self.broker());
                        let map_is_b = is_instance_of_node_type(map_ref, b, self.broker());
                        check_implies!(
                            map_is_a || map_is_b,
                            is_instance_of_node_type(map_ref, join_type, self.broker()),
                            c"map_is_a || map_is_b implies IsInstanceOfNodeType(map_ref, join_type, broker())"
                        );
                        check_implies!(
                            !is_instance_of_node_type(map_ref, join_type, self.broker()),
                            !(map_is_a && map_is_b),
                            c"!IsInstanceOfNodeType(map_ref, join_type, broker()) implies !(map_is_a && map_is_b)"
                        );
                    }
                }
            }
            inc(idx.p());
        }
    }
}

pub static MAGLEV_TEST_NODE_TYPE_UNION_IS_CONSISTENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_maglev_test_node_type_union_is_consistent_test_test_info() {
    *MAGLEV_TEST_NODE_TYPE_UNION_IS_CONSISTENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevTest".p(), rt::zeroed!(allocator<i8>))).0), c"NodeTypeUnionIsConsistent".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/node-type-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 130)).0), get_type_id_maglev_test(), SuiteApiResolver::<MaglevTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/node-type-unittest.cc".p(), 130), SuiteApiResolver::<MaglevTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/node-type-unittest.cc".p(), 130), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevTestNodeTypeUnionIsConsistentTest>(TestFactoryImpl::<MaglevTestNodeTypeUnionIsConsistentTest>::new_maglev_test_node_type_union_is_consistent_test())).0).release().cast())
    };
}

impl MaglevTestNodeTypeUnionIsConsistentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_TEST_NODE_TYPE_UNION_IS_CONSISTENT_TEST_VTABLE));
        // Ensure UnionType is consistent with actual maps.
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTestNodeTypeUnionIsConsistentTestVtable {
    pub destroy: unsafe fn(*mut MaglevTestNodeTypeUnionIsConsistentTest),
    pub delete: unsafe fn(*mut MaglevTestNodeTypeUnionIsConsistentTest),
    pub set_up: unsafe fn(*mut MaglevTestNodeTypeUnionIsConsistentTest),
    pub tear_down: unsafe fn(*mut MaglevTestNodeTypeUnionIsConsistentTest),
    pub test_body: unsafe fn(*mut MaglevTestNodeTypeUnionIsConsistentTest),
    pub setup: unsafe fn(*mut MaglevTestNodeTypeUnionIsConsistentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_TEST_NODE_TYPE_UNION_IS_CONSISTENT_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevTestNodeTypeUnionIsConsistentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevTestNodeTypeUnionIsConsistentTestVtable {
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

/// Ensure that we can never get a node_type_is_never_standalone violation with
/// a CombineType.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTestCombinationsOfCombinedNodeTypesAreAllowedTest {
    pub base: MaglevTest,
}

rt::derives!(MaglevTestCombinationsOfCombinedNodeTypesAreAllowedTest, base: MaglevTest);

impl MaglevTestCombinationsOfCombinedNodeTypesAreAllowedTest {
    pub unsafe fn test_body(&self) {
        for a in rt::values(ALL_NODE_TYPES.p().begin(), ALL_NODE_TYPES.p().end()) {
            if node_type_is_never_standalone(a) {
                continue;
            }
            for b in rt::values(ALL_NODE_TYPES.p().begin(), ALL_NODE_TYPES.p().end()) {
                if node_type_is_never_standalone(b) {
                    continue;
                }
                let combined_type = intersect_type(a, b);
                check!(!node_type_is_never_standalone(combined_type), c"!NodeTypeIsNeverStandalone(combined_type)");
            }
        }
    }
}

pub static MAGLEV_TEST_COMBINATIONS_OF_COMBINED_NODE_TYPES_ARE_ALLOWED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_test_combinations_of_combined_node_types_are_allowed_test_test_info() {
    *MAGLEV_TEST_COMBINATIONS_OF_COMBINED_NODE_TYPES_ARE_ALLOWED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevTest".p(), rt::zeroed!(allocator<i8>))).0), c"CombinationsOfCombinedNodeTypesAreAllowed".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/node-type-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 156)).0), get_type_id_maglev_test(), SuiteApiResolver::<MaglevTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/node-type-unittest.cc".p(), 156), SuiteApiResolver::<MaglevTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/node-type-unittest.cc".p(), 156), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevTestCombinationsOfCombinedNodeTypesAreAllowedTest>(TestFactoryImpl::<MaglevTestCombinationsOfCombinedNodeTypesAreAllowedTest>::new_maglev_test_combinations_of_combined_node_types_are_allowed_test())).0).release().cast())
    };
}

impl MaglevTestCombinationsOfCombinedNodeTypesAreAllowedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_TEST_COMBINATIONS_OF_COMBINED_NODE_TYPES_ARE_ALLOWED_TEST_VTABLE));
        // Ensure that we can never get a node_type_is_never_standalone violation with
        // a CombineType.
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTestCombinationsOfCombinedNodeTypesAreAllowedTestVtable {
    pub destroy: unsafe fn(*mut MaglevTestCombinationsOfCombinedNodeTypesAreAllowedTest),
    pub delete: unsafe fn(*mut MaglevTestCombinationsOfCombinedNodeTypesAreAllowedTest),
    pub set_up: unsafe fn(*mut MaglevTestCombinationsOfCombinedNodeTypesAreAllowedTest),
    pub tear_down: unsafe fn(*mut MaglevTestCombinationsOfCombinedNodeTypesAreAllowedTest),
    pub test_body: unsafe fn(*mut MaglevTestCombinationsOfCombinedNodeTypesAreAllowedTest),
    pub setup:
        unsafe fn(*mut MaglevTestCombinationsOfCombinedNodeTypesAreAllowedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_TEST_COMBINATIONS_OF_COMBINED_NODE_TYPES_ARE_ALLOWED_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevTestCombinationsOfCombinedNodeTypesAreAllowedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevTestCombinationsOfCombinedNodeTypesAreAllowedTestVtable {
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
