// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/maglev/node-type-unittest.cc

use crate::include::v8_internal::NULL_ADDRESS;
use crate::lib::hash_table::{HashConstIteratorU32HashNodePtr, ne_hash_const_iterator};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrMaglevTestCombinationsOfCombinedNodeTypesAreAllowedTest,
    UniquePtrMaglevTestConstantNodeTypeApproximationIsConsistentTest, UniquePtrMaglevTestEmptyTypeIsAnythingTest,
    UniquePtrMaglevTestNodeTypeApproximationIsConsistentTest, UniquePtrMaglevTestNodeTypeIntersectIsConsistentTest,
    UniquePtrMaglevTestNodeTypeMissingEntriesExistTest, UniquePtrMaglevTestNodeTypeSmokeTestsTest,
    UniquePtrMaglevTestNodeTypeUnionIsConsistentTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::lib::unordered_set::UnorderedSetU32;
use crate::src::base::logging::{check, check_eq_4, check_implies, v8_fatal};
use crate::src::common::globals::PtrComprCageBase;
use crate::src::compiler::heap_refs::{HeapObjectRef, MapRef};
use crate::src::compiler::js_heap_broker::make_ref;
use crate::src::execution::isolate::Isolate;
use crate::src::maglev::maglev_node_type::{
    NodeType, NodeTypeIsVariant, empty_node_type, intersect_type, is_empty_node_type, is_instance_of_node_type,
    node_type, node_type_is, node_type_is_never_standalone, static_type_for_constant, static_type_for_map, union_type,
};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{HeapObject, is_map};
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::roots::roots::{RootIndex, RootsTable, inc};
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_node_type;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_maglev_test;
use crate::test_::unittests::maglev::maglev_test::MaglevTest;
use crate::test_::unittests::test_utils::WithInternalIsolateMixinTestWithContext;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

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
    rt::Global::new(initializer_list::<u32> { __begin: ALL_NODE_TYPES_VALUE.p() as *const NodeType, __size: 38 });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTestNodeTypeSmokeTestsTest {
    pub base: MaglevTest,
}

impl MaglevTestNodeTypeSmokeTestsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // A couple of quick sanity checks that the type inference works.
        check!(
            node_type_is(node_type::NUMBER_OR_BOOLEAN, node_type::NUMBER_OR_ODDBALL, NodeTypeIsVariant::AllowNone),
            c"NodeTypeIs(NodeType::kNumberOrBoolean, NodeType::kNumberOrOddball)"
        );
        check!(
            !node_type_is(node_type::NUMBER_OR_ODDBALL, node_type::NUMBER_OR_BOOLEAN, NodeTypeIsVariant::AllowNone),
            c"!NodeTypeIs(NodeType::kNumberOrOddball, NodeType::kNumberOrBoolean)"
        );
        let _cmp = cmp_eq_impl_node_type(
            intersect_type(node_type::NUMBER_OR_BOOLEAN, node_type::NUMBER_OR_ODDBALL),
            node_type::NUMBER_OR_BOOLEAN,
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"IntersectType(NodeType::kNumberOrBoolean, NodeType::kNumberOrOddball) == NodeType::kNumberOrBoolean"
        );
        let _cmp = cmp_eq_impl_node_type(
            union_type(node_type::NUMBER_OR_BOOLEAN, node_type::NUMBER_OR_ODDBALL),
            node_type::NUMBER_OR_ODDBALL,
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"UnionType(NodeType::kNumberOrBoolean, NodeType::kNumberOrOddball) == NodeType::kNumberOrOddball"
        );
        check!(
            !node_type_is(node_type::STRING_WRAPPER, node_type::NAME, NodeTypeIsVariant::AllowNone),
            c"!NodeTypeIs(NodeType::kStringWrapper, NodeType::kName)"
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevTestNodeTypeSmokeTestsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NodeTypeSmokeTests".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    20,
                );
                t_2.live()
            },
            get_type_id_maglev_test(),
            SuiteApiResolver::<MaglevTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                20,
            ),
            SuiteApiResolver::<MaglevTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                20,
            ),
            UniquePtrMaglevTestNodeTypeSmokeTestsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevTestNodeTypeSmokeTestsTest>>(TestFactoryImplVtable::<MaglevTestNodeTypeSmokeTestsTest>::new_maglev_test_node_type_smoke_tests_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevTestNodeTypeSmokeTestsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevTest::construct(this as *mut MaglevTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_TEST_NODE_TYPE_SMOKE_TESTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevTest::destroy(this as *mut MaglevTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevTestNodeTypeSmokeTestsTestVtable {
        destroy: MaglevTestNodeTypeSmokeTestsTest::destroy,
        delete: |p0| unsafe {
            MaglevTestNodeTypeSmokeTestsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevTestNodeTypeSmokeTestsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTestEmptyTypeIsAnythingTest {
    pub base: MaglevTest,
}

impl MaglevTestEmptyTypeIsAnythingTest {
    pub unsafe fn test_body(this: *mut Self) {
        for a in rt::values((*ALL_NODE_TYPES.p()).begin(), (*ALL_NODE_TYPES.p()).end()) {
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

pub static MAGLEV_TEST_EMPTY_TYPE_IS_ANYTHING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_maglev_test_empty_type_is_anything_test_test_info() {
    *MAGLEV_TEST_EMPTY_TYPE_IS_ANYTHING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevTestEmptyTypeIsAnythingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EmptyTypeIsAnything".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    34,
                );
                t_2.live()
            },
            get_type_id_maglev_test(),
            SuiteApiResolver::<MaglevTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                34,
            ),
            SuiteApiResolver::<MaglevTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                34,
            ),
            UniquePtrMaglevTestEmptyTypeIsAnythingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevTestEmptyTypeIsAnythingTest>>(TestFactoryImplVtable::<MaglevTestEmptyTypeIsAnythingTest>::new_maglev_test_empty_type_is_anything_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevTestEmptyTypeIsAnythingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevTest::construct(this as *mut MaglevTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_TEST_EMPTY_TYPE_IS_ANYTHING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevTest::destroy(this as *mut MaglevTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevTestEmptyTypeIsAnythingTestVtable {
        destroy: MaglevTestEmptyTypeIsAnythingTest::destroy,
        delete: |p0| unsafe {
            MaglevTestEmptyTypeIsAnythingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevTestEmptyTypeIsAnythingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Allow-list of types we have consciously omitted from the combined types since
/// they are not needed often.
pub static MISSING_ENTRIES: rt::Global<UnorderedSetU32> = rt::Global::zeroed();

pub unsafe fn start_missing_entries() {
    UnorderedSetU32::construct(
        MISSING_ENTRIES.p(),
        initializer_list::<u32> {
            __begin: &[
                intersect_type(node_type::NUMBER_OR_ODDBALL, node_type::ANY_HEAP_OBJECT),
                intersect_type(node_type::NUMBER_OR_BOOLEAN, node_type::ANY_HEAP_OBJECT),
            ] as *const [NodeType; 2] as *const NodeType,
            __size: 2,
        },
    );
    rt::at_exit!(MISSING_ENTRIES.p());
}

/// The missing node types must be inhabited.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTestNodeTypeMissingEntriesExistTest {
    pub base: MaglevTest,
}

impl MaglevTestNodeTypeMissingEntriesExistTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut begin = UnorderedSetU32::begin(MISSING_ENTRIES.p());
        let end = UnorderedSetU32::end(MISSING_ENTRIES.p());
        while ne_hash_const_iterator::<NodeType, NodeType>(begin, end) {
            'next: {
                let missing = *begin.deref();
                if node_type_is_never_standalone(missing) {
                    break 'next;
                }
                check!(!is_empty_node_type(missing), c"!IsEmptyNodeType(missing)");
            }
            HashConstIteratorU32HashNodePtr::inc(&raw mut begin);
        }
    }
}

pub static MAGLEV_TEST_NODE_TYPE_MISSING_ENTRIES_EXIST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_maglev_test_node_type_missing_entries_exist_test_test_info() {
    *MAGLEV_TEST_NODE_TYPE_MISSING_ENTRIES_EXIST_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevTestNodeTypeMissingEntriesExistTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NodeTypeMissingEntriesExist".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    51,
                );
                t_2.live()
            },
            get_type_id_maglev_test(),
            SuiteApiResolver::<MaglevTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                51,
            ),
            SuiteApiResolver::<MaglevTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                51,
            ),
            UniquePtrMaglevTestNodeTypeMissingEntriesExistTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevTestNodeTypeMissingEntriesExistTest>>(TestFactoryImplVtable::<MaglevTestNodeTypeMissingEntriesExistTest>::new_maglev_test_node_type_missing_entries_exist_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevTestNodeTypeMissingEntriesExistTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevTest::construct(this as *mut MaglevTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_TEST_NODE_TYPE_MISSING_ENTRIES_EXIST_TEST_VTABLE.0.0.slots as *const rt::Table;
        // The missing node types must be inhabited.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevTest::destroy(this as *mut MaglevTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevTestNodeTypeMissingEntriesExistTestVtable {
        destroy: MaglevTestNodeTypeMissingEntriesExistTest::destroy,
        delete: |p0| unsafe {
            MaglevTestNodeTypeMissingEntriesExistTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevTestNodeTypeMissingEntriesExistTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Ensure static_type_for_constant is consistent with actual objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTestConstantNodeTypeApproximationIsConsistentTest {
    pub base: MaglevTest,
}

impl MaglevTestConstantNodeTypeApproximationIsConsistentTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut idx = RootIndex::FirstRoot;
        while idx as u16 <= RootIndex::LastRoot as u16 {
            'next: {
                if matches!(idx, RootIndex::WasmNull) {
                    break 'next;
                }
                let obj = RootsTable::slot(
                    Isolate::roots_table(WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    )),
                    idx,
                )
                .load_with_cage_base(PtrComprCageBase::from_isolate(
                    WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    ),
                ));
                if obj.base.ptr() == NULL_ADDRESS || !obj.base.is_heap_object() {
                    break 'next;
                }
                let ref_ = make_ref::<TaggedHeapObject, HeapObjectRef, HeapObject>(
                    MaglevTest::broker(this as *mut MaglevTest),
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(obj),
                );
                let t = static_type_for_constant(MaglevTest::broker(this as *mut MaglevTest), ref_.base);
                check!(!is_empty_node_type(t), c"!IsEmptyNodeType(t)");
                for a in rt::values((*ALL_NODE_TYPES.p()).begin(), (*ALL_NODE_TYPES.p()).end()) {
                    if node_type_is_never_standalone(a) {
                        continue;
                    }
                    let is_instance = is_instance_of_node_type(
                        HeapObjectRef::map(&raw const ref_, MaglevTest::broker(this as *mut MaglevTest)),
                        a,
                        MaglevTest::broker(this as *mut MaglevTest),
                    );
                    let is_subtype = node_type_is(t, a, NodeTypeIsVariant::AllowNone);
                    check_implies!(is_subtype, is_instance, c"is_subtype implies is_instance");
                    check_implies!(!is_instance, !is_subtype, c"!is_instance implies !is_subtype");
                }
            }
            inc(&raw mut idx);
        }
    }
}

pub static MAGLEV_TEST_CONSTANT_NODE_TYPE_APPROXIMATION_IS_CONSISTENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_test_constant_node_type_approximation_is_consistent_test_test_info() {
    *MAGLEV_TEST_CONSTANT_NODE_TYPE_APPROXIMATION_IS_CONSISTENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevTestConstantNodeTypeApproximationIsConsistentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConstantNodeTypeApproximationIsConsistent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    66,
                );
                t_2.live()
            },
            get_type_id_maglev_test(),
            SuiteApiResolver::<MaglevTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                66,
            ),
            SuiteApiResolver::<MaglevTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                66,
            ),
            UniquePtrMaglevTestConstantNodeTypeApproximationIsConsistentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevTestConstantNodeTypeApproximationIsConsistentTest>>(TestFactoryImplVtable::<MaglevTestConstantNodeTypeApproximationIsConsistentTest>::new_maglev_test_constant_node_type_approximation_is_consistent_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevTestConstantNodeTypeApproximationIsConsistentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevTest::construct(this as *mut MaglevTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_TEST_CONSTANT_NODE_TYPE_APPROXIMATION_IS_CONSISTENT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Ensure static_type_for_constant is consistent with actual objects.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevTest::destroy(this as *mut MaglevTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevTestConstantNodeTypeApproximationIsConsistentTestVtable {
        destroy: MaglevTestConstantNodeTypeApproximationIsConsistentTest::destroy,
        delete: |p0| unsafe {
            MaglevTestConstantNodeTypeApproximationIsConsistentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevTestConstantNodeTypeApproximationIsConsistentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Ensure static_type_for_map is consistent with actual maps.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTestNodeTypeApproximationIsConsistentTest {
    pub base: MaglevTest,
}

impl MaglevTestNodeTypeApproximationIsConsistentTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut idx = RootIndex::FirstRoot;
        while idx as u16 <= RootIndex::LastRoot as u16 {
            'next: {
                if matches!(idx, RootIndex::WasmNull) {
                    break 'next;
                }
                let obj = RootsTable::slot(
                    Isolate::roots_table(WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    )),
                    idx,
                )
                .load_with_cage_base(PtrComprCageBase::from_isolate(
                    WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    ),
                ));
                if obj.base.ptr() == NULL_ADDRESS || !is_map(obj) {
                    break 'next;
                }
                let map = cast::<TaggedObject, Tagged<Map>, Map, Object>(obj);
                let map_ref = make_ref::<Tagged<Map>, MapRef, Map>(MaglevTest::broker(this as *mut MaglevTest), map);
                for a in rt::values((*ALL_NODE_TYPES.p()).begin(), (*ALL_NODE_TYPES.p()).end()) {
                    if node_type_is_never_standalone(a) {
                        continue;
                    }
                    let is_instance = is_instance_of_node_type(map_ref, a, MaglevTest::broker(this as *mut MaglevTest));
                    let is_subtype = node_type_is(
                        static_type_for_map(map_ref, MaglevTest::broker(this as *mut MaglevTest)),
                        a,
                        NodeTypeIsVariant::AllowNone,
                    );
                    check_implies!(is_subtype, is_instance, c"is_subtype implies is_instance");
                    check_implies!(!is_instance, !is_subtype, c"!is_instance implies !is_subtype");
                }
            }
            inc(&raw mut idx);
        }
    }
}

pub static MAGLEV_TEST_NODE_TYPE_APPROXIMATION_IS_CONSISTENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_test_node_type_approximation_is_consistent_test_test_info() {
    *MAGLEV_TEST_NODE_TYPE_APPROXIMATION_IS_CONSISTENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevTestNodeTypeApproximationIsConsistentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NodeTypeApproximationIsConsistent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    85,
                );
                t_2.live()
            },
            get_type_id_maglev_test(),
            SuiteApiResolver::<MaglevTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                85,
            ),
            SuiteApiResolver::<MaglevTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                85,
            ),
            UniquePtrMaglevTestNodeTypeApproximationIsConsistentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevTestNodeTypeApproximationIsConsistentTest>>(TestFactoryImplVtable::<MaglevTestNodeTypeApproximationIsConsistentTest>::new_maglev_test_node_type_approximation_is_consistent_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevTestNodeTypeApproximationIsConsistentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevTest::construct(this as *mut MaglevTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_TEST_NODE_TYPE_APPROXIMATION_IS_CONSISTENT_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Ensure static_type_for_map is consistent with actual maps.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevTest::destroy(this as *mut MaglevTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevTestNodeTypeApproximationIsConsistentTestVtable {
        destroy: MaglevTestNodeTypeApproximationIsConsistentTest::destroy,
        delete: |p0| unsafe {
            MaglevTestNodeTypeApproximationIsConsistentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevTestNodeTypeApproximationIsConsistentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Ensure intersect_type is consistent with actual maps.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTestNodeTypeIntersectIsConsistentTest {
    pub base: MaglevTest,
}

impl MaglevTestNodeTypeIntersectIsConsistentTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut idx = RootIndex::FirstRoot;
        while idx as u16 <= RootIndex::LastRoot as u16 {
            'next: {
                if matches!(idx, RootIndex::WasmNull) {
                    break 'next;
                }
                let obj = RootsTable::slot(
                    Isolate::roots_table(WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    )),
                    idx,
                )
                .load_with_cage_base(PtrComprCageBase::from_isolate(
                    WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    ),
                ));
                if obj.base.ptr() == NULL_ADDRESS || !is_map(obj) {
                    break 'next;
                }
                let map = cast::<TaggedObject, Tagged<Map>, Map, Object>(obj);
                let map_ref = make_ref::<Tagged<Map>, MapRef, Map>(MaglevTest::broker(this as *mut MaglevTest), map);
                for a in rt::values((*ALL_NODE_TYPES.p()).begin(), (*ALL_NODE_TYPES.p()).end()) {
                    if node_type_is_never_standalone(a) {
                        continue;
                    }
                    for b in rt::values((*ALL_NODE_TYPES.p()).begin(), (*ALL_NODE_TYPES.p()).end()) {
                        if node_type_is_never_standalone(b) {
                            continue;
                        }
                        let combined_type = intersect_type(a, b);
                        let map_is_a =
                            is_instance_of_node_type(map_ref, a, MaglevTest::broker(this as *mut MaglevTest));
                        let map_is_b =
                            is_instance_of_node_type(map_ref, b, MaglevTest::broker(this as *mut MaglevTest));
                        let is_instance = is_instance_of_node_type(
                            map_ref,
                            combined_type,
                            MaglevTest::broker(this as *mut MaglevTest),
                        );
                        check_eq_4!(is_instance, map_is_a && map_is_b, c"is_instance == map_is_a && map_is_b");
                    }
                }
            }
            inc(&raw mut idx);
        }
    }
}

pub static MAGLEV_TEST_NODE_TYPE_INTERSECT_IS_CONSISTENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_maglev_test_node_type_intersect_is_consistent_test_test_info() {
    *MAGLEV_TEST_NODE_TYPE_INTERSECT_IS_CONSISTENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevTestNodeTypeIntersectIsConsistentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NodeTypeIntersectIsConsistent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    104,
                );
                t_2.live()
            },
            get_type_id_maglev_test(),
            SuiteApiResolver::<MaglevTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                104,
            ),
            SuiteApiResolver::<MaglevTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                104,
            ),
            UniquePtrMaglevTestNodeTypeIntersectIsConsistentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevTestNodeTypeIntersectIsConsistentTest>>(TestFactoryImplVtable::<MaglevTestNodeTypeIntersectIsConsistentTest>::new_maglev_test_node_type_intersect_is_consistent_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevTestNodeTypeIntersectIsConsistentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevTest::construct(this as *mut MaglevTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_TEST_NODE_TYPE_INTERSECT_IS_CONSISTENT_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Ensure intersect_type is consistent with actual maps.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevTest::destroy(this as *mut MaglevTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevTestNodeTypeIntersectIsConsistentTestVtable {
        destroy: MaglevTestNodeTypeIntersectIsConsistentTest::destroy,
        delete: |p0| unsafe {
            MaglevTestNodeTypeIntersectIsConsistentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevTestNodeTypeIntersectIsConsistentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Ensure UnionType is consistent with actual maps.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTestNodeTypeUnionIsConsistentTest {
    pub base: MaglevTest,
}

impl MaglevTestNodeTypeUnionIsConsistentTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut idx = RootIndex::FirstRoot;
        while idx as u16 <= RootIndex::LastRoot as u16 {
            'next: {
                if matches!(idx, RootIndex::WasmNull) {
                    break 'next;
                }
                let obj = RootsTable::slot(
                    Isolate::roots_table(WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    )),
                    idx,
                )
                .load_with_cage_base(PtrComprCageBase::from_isolate(
                    WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    ),
                ));
                if obj.base.ptr() == NULL_ADDRESS || !is_map(obj) {
                    break 'next;
                }
                let map = cast::<TaggedObject, Tagged<Map>, Map, Object>(obj);
                let map_ref = make_ref::<Tagged<Map>, MapRef, Map>(MaglevTest::broker(this as *mut MaglevTest), map);
                for a in rt::values((*ALL_NODE_TYPES.p()).begin(), (*ALL_NODE_TYPES.p()).end()) {
                    if node_type_is_never_standalone(a) {
                        continue;
                    }
                    for b in rt::values((*ALL_NODE_TYPES.p()).begin(), (*ALL_NODE_TYPES.p()).end()) {
                        if node_type_is_never_standalone(b) {
                            continue;
                        }
                        let join_type = union_type(a, b);
                        let map_is_a =
                            is_instance_of_node_type(map_ref, a, MaglevTest::broker(this as *mut MaglevTest));
                        let map_is_b =
                            is_instance_of_node_type(map_ref, b, MaglevTest::broker(this as *mut MaglevTest));
                        check_implies!(
                            map_is_a || map_is_b,
                            is_instance_of_node_type(map_ref, join_type, MaglevTest::broker(this as *mut MaglevTest)),
                            c"map_is_a || map_is_b implies IsInstanceOfNodeType(map_ref, join_type, broker())"
                        );
                        check_implies!(
                            !is_instance_of_node_type(map_ref, join_type, MaglevTest::broker(this as *mut MaglevTest)),
                            !(map_is_a && map_is_b),
                            c"!IsInstanceOfNodeType(map_ref, join_type, broker()) implies !(map_is_a && map_is_b)"
                        );
                    }
                }
            }
            inc(&raw mut idx);
        }
    }
}

pub static MAGLEV_TEST_NODE_TYPE_UNION_IS_CONSISTENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_maglev_test_node_type_union_is_consistent_test_test_info() {
    *MAGLEV_TEST_NODE_TYPE_UNION_IS_CONSISTENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevTestNodeTypeUnionIsConsistentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NodeTypeUnionIsConsistent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    130,
                );
                t_2.live()
            },
            get_type_id_maglev_test(),
            SuiteApiResolver::<MaglevTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                130,
            ),
            SuiteApiResolver::<MaglevTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                130,
            ),
            UniquePtrMaglevTestNodeTypeUnionIsConsistentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevTestNodeTypeUnionIsConsistentTest>>(TestFactoryImplVtable::<MaglevTestNodeTypeUnionIsConsistentTest>::new_maglev_test_node_type_union_is_consistent_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevTestNodeTypeUnionIsConsistentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevTest::construct(this as *mut MaglevTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_TEST_NODE_TYPE_UNION_IS_CONSISTENT_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Ensure UnionType is consistent with actual maps.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevTest::destroy(this as *mut MaglevTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevTestNodeTypeUnionIsConsistentTestVtable {
        destroy: MaglevTestNodeTypeUnionIsConsistentTest::destroy,
        delete: |p0| unsafe {
            MaglevTestNodeTypeUnionIsConsistentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevTestNodeTypeUnionIsConsistentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Ensure that we can never get a node_type_is_never_standalone violation with
/// a CombineType.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTestCombinationsOfCombinedNodeTypesAreAllowedTest {
    pub base: MaglevTest,
}

impl MaglevTestCombinationsOfCombinedNodeTypesAreAllowedTest {
    pub unsafe fn test_body(this: *mut Self) {
        for a in rt::values((*ALL_NODE_TYPES.p()).begin(), (*ALL_NODE_TYPES.p()).end()) {
            if node_type_is_never_standalone(a) {
                continue;
            }
            for b in rt::values((*ALL_NODE_TYPES.p()).begin(), (*ALL_NODE_TYPES.p()).end()) {
                if node_type_is_never_standalone(b) {
                    continue;
                }
                let combined_type = intersect_type(a, b);
                check!(!node_type_is_never_standalone(combined_type), c"!NodeTypeIsNeverStandalone(combined_type)");
            }
        }
    }
}

pub static MAGLEV_TEST_COMBINATIONS_OF_COMBINED_NODE_TYPES_ARE_ALLOWED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_test_combinations_of_combined_node_types_are_allowed_test_test_info() {
    *MAGLEV_TEST_COMBINATIONS_OF_COMBINED_NODE_TYPES_ARE_ALLOWED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevTestCombinationsOfCombinedNodeTypesAreAllowedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CombinationsOfCombinedNodeTypesAreAllowed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    156,
                );
                t_2.live()
            },
            get_type_id_maglev_test(),
            SuiteApiResolver::<MaglevTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                156,
            ),
            SuiteApiResolver::<MaglevTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                156,
            ),
            UniquePtrMaglevTestCombinationsOfCombinedNodeTypesAreAllowedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevTestCombinationsOfCombinedNodeTypesAreAllowedTest>>(TestFactoryImplVtable::<MaglevTestCombinationsOfCombinedNodeTypesAreAllowedTest>::new_maglev_test_combinations_of_combined_node_types_are_allowed_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevTestCombinationsOfCombinedNodeTypesAreAllowedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevTest::construct(this as *mut MaglevTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_TEST_COMBINATIONS_OF_COMBINED_NODE_TYPES_ARE_ALLOWED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Ensure that we can never get a node_type_is_never_standalone violation with
        // a CombineType.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevTest::destroy(this as *mut MaglevTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevTestCombinationsOfCombinedNodeTypesAreAllowedTestVtable {
        destroy: MaglevTestCombinationsOfCombinedNodeTypesAreAllowedTest::destroy,
        delete: |p0| unsafe {
            MaglevTestCombinationsOfCombinedNodeTypesAreAllowedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevTestCombinationsOfCombinedNodeTypesAreAllowedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
