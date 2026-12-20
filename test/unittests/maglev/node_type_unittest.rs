// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/maglev/node-type-unittest.cc

use crate::include::v8_internal::kNullAddress;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__hash_table::{__Cr_op_ne_T_T_abc4b, __hash_const_iterator___hash_node_u32_void_ptr_ptr};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_9032_99032, make_unique_T_712, unique_ptr_05f7, unique_ptr_07b6, unique_ptr_29dc, unique_ptr_7948,
    unique_ptr_9408, unique_ptr_c9eb, unique_ptr_da73,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::lib::unordered_set::unordered_set_u32;
use crate::src::base::logging::{CmpEQImpl_bool_bool, V8_Fatal, base_CmpEQImpl_T_T_424_d44c1};
use crate::src::common::globals::PtrComprCageBase;
use crate::src::compiler::heap_refs::HeapObjectRef;
use crate::src::compiler::js_heap_broker::{MakeRef_HeapObject_Tagged_HeapObject, MakeRef_Map_Tagged_Map};
use crate::src::execution::isolate::Isolate;
use crate::src::maglev::maglev_node_type::{
    EmptyNodeType, IntersectType, IsEmptyNodeType, IsInstanceOfNodeType, NodeType, NodeTypeIs,
    NodeTypeIsNeverStandalone, StaticTypeForConstant, StaticTypeForMap, UnionType, node_type, node_type_is_variant,
};
use crate::src::objects::casting::{Cast_HeapObject_Object_Tagged, internal_Cast_Tagged_Object_SourceLocation_520_19179};
use crate::src::objects::heap_object::IsMap;
use crate::src::objects::map::Map;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::roots::roots::{RootsTable, op_inc, root_index};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_MaglevTest;
use crate::test_::unittests::maglev::maglev_test::MaglevTest;
use crate::test_::unittests::test_utils::{
    TestWithIsolate, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub static kAllNodeTypes_value: rt::Const<[NodeType; 38]> = rt::Const::new([
    node_type::kSmi,
    node_type::kHeapNumber,
    node_type::kNull,
    node_type::kUndefined,
    node_type::kBoolean,
    node_type::kSymbol,
    node_type::kInternalizedString,
    node_type::kOtherString,
    node_type::kContext,
    node_type::kStringWrapper,
    node_type::kJSArray,
    node_type::kJSFunction,
    node_type::kOtherCallable,
    node_type::kJSDataView,
    node_type::kJSGeneratorObject,
    node_type::kOtherHeapObject,
    node_type::kOtherJSReceiver,
    node_type::kBigInt,
    node_type::kUnknown,
    node_type::kNone,
    node_type::kCallable,
    node_type::kNullOrUndefined,
    node_type::kOddball,
    node_type::kNumber,
    node_type::kNumeric,
    node_type::kNumberOrBoolean,
    node_type::kNumberOrUndefined,
    node_type::kNumberOrOddball,
    node_type::kString,
    node_type::kStringOrStringWrapper,
    node_type::kStringOrOddball,
    node_type::kName,
    node_type::kJSPrimitive,
    node_type::kJSReceiver,
    node_type::kJSReceiverOrNull,
    node_type::kJSReceiverOrNullOrUndefined,
    node_type::kNotUndetectable,
    node_type::kAnyHeapObject,
]);

pub static kAllNodeTypes: rt::Global<initializer_list<u32>> =
    rt::Global::new(initializer_list::<u32> { __begin_: kAllNodeTypes_value.p() as *const NodeType, __size_: 38 });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTest_NodeTypeSmokeTests_Test {
    pub base: MaglevTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTest_NodeTypeSmokeTests_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevTest_NodeTypeSmokeTests_Test),
    pub delete: unsafe fn(*mut MaglevTest_NodeTypeSmokeTests_Test),
    pub SetUp: unsafe fn(*mut MaglevTest_NodeTypeSmokeTests_Test),
    pub TearDown: unsafe fn(*mut MaglevTest_NodeTypeSmokeTests_Test),
    pub TestBody: unsafe fn(*mut MaglevTest_NodeTypeSmokeTests_Test),
    pub Setup: unsafe fn(*mut MaglevTest_NodeTypeSmokeTests_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevTest_NodeTypeSmokeTests_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevTest_NodeTypeSmokeTests_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevTest_NodeTypeSmokeTests_Test_vtable {
        destroy: MaglevTest_NodeTypeSmokeTests_Test::dtor,
        delete: |p0| unsafe {
            MaglevTest_NodeTypeSmokeTests_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevTest_NodeTypeSmokeTests_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevTest_NodeTypeSmokeTests_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevTest::ctor(this as *mut MaglevTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevTest_NodeTypeSmokeTests_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // A couple of quick sanity checks that the type inference works.
        rt::check!(
            NodeTypeIs(node_type::kNumberOrBoolean, node_type::kNumberOrOddball, node_type_is_variant::kAllowNone),
            V8_Fatal,
            c"NodeTypeIs(NodeType::kNumberOrBoolean, NodeType::kNumberOrOddball)"
        );
        rt::check!(
            !NodeTypeIs(node_type::kNumberOrOddball, node_type::kNumberOrBoolean, node_type_is_variant::kAllowNone),
            V8_Fatal,
            c"!NodeTypeIs(NodeType::kNumberOrOddball, NodeType::kNumberOrBoolean)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_d44c1(
            IntersectType(node_type::kNumberOrBoolean, node_type::kNumberOrOddball),
            node_type::kNumberOrBoolean,
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"IntersectType(NodeType::kNumberOrBoolean, NodeType::kNumberOrOddball) == NodeType::kNumberOrBoolean"
        );
        let _cmp = base_CmpEQImpl_T_T_424_d44c1(
            UnionType(node_type::kNumberOrBoolean, node_type::kNumberOrOddball),
            node_type::kNumberOrOddball,
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"UnionType(NodeType::kNumberOrBoolean, NodeType::kNumberOrOddball) == NodeType::kNumberOrOddball"
        );
        rt::check!(
            !NodeTypeIs(node_type::kStringWrapper, node_type::kName, node_type_is_variant::kAllowNone),
            V8_Fatal,
            c"!NodeTypeIs(NodeType::kStringWrapper, NodeType::kName)"
        );
    }
}

pub static MaglevTest_NodeTypeSmokeTests_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MaglevTest_NodeTypeSmokeTests_Test_test_info_() {
    *MaglevTest_NodeTypeSmokeTests_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_da73);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NodeTypeSmokeTests".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_MaglevTest(),
            SuiteApiResolver::<MaglevTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                20,
            ),
            SuiteApiResolver::<MaglevTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                20,
            ),
            unique_ptr_da73::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MaglevTest_NodeTypeSmokeTests_Test>>(TestFactoryImpl::<
                    MaglevTest_NodeTypeSmokeTests_Test,
                >::internal_new_5e2de(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevTest_NodeTypeSmokeTests_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevTest::dtor(this as *mut MaglevTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTest_EmptyTypeIsAnything_Test {
    pub base: MaglevTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTest_EmptyTypeIsAnything_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevTest_EmptyTypeIsAnything_Test),
    pub delete: unsafe fn(*mut MaglevTest_EmptyTypeIsAnything_Test),
    pub SetUp: unsafe fn(*mut MaglevTest_EmptyTypeIsAnything_Test),
    pub TearDown: unsafe fn(*mut MaglevTest_EmptyTypeIsAnything_Test),
    pub TestBody: unsafe fn(*mut MaglevTest_EmptyTypeIsAnything_Test),
    pub Setup: unsafe fn(*mut MaglevTest_EmptyTypeIsAnything_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevTest_EmptyTypeIsAnything_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevTest_EmptyTypeIsAnything_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevTest_EmptyTypeIsAnything_Test_vtable {
        destroy: MaglevTest_EmptyTypeIsAnything_Test::dtor,
        delete: |p0| unsafe {
            MaglevTest_EmptyTypeIsAnything_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevTest_EmptyTypeIsAnything_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevTest_EmptyTypeIsAnything_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevTest::ctor(this as *mut MaglevTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevTest_EmptyTypeIsAnything_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for a in rt::values((*kAllNodeTypes.p()).begin(), (*kAllNodeTypes.p()).end()) {
            if NodeTypeIsNeverStandalone(a) {
                continue;
            }
            rt::check!(
                NodeTypeIs(EmptyNodeType(), a, node_type_is_variant::kAllowNone),
                V8_Fatal,
                c"NodeTypeIs(EmptyNodeType(), a, NodeTypeIsVariant::kAllowNone)"
            );
        }
    }
}

pub static MaglevTest_EmptyTypeIsAnything_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MaglevTest_EmptyTypeIsAnything_Test_test_info_() {
    *MaglevTest_EmptyTypeIsAnything_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_07b6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EmptyTypeIsAnything".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_MaglevTest(),
            SuiteApiResolver::<MaglevTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                34,
            ),
            SuiteApiResolver::<MaglevTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                34,
            ),
            unique_ptr_07b6::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<MaglevTest_EmptyTypeIsAnything_Test>>(TestFactoryImpl::<
                        MaglevTest_EmptyTypeIsAnything_Test,
                    >::internal_new_59423(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevTest_EmptyTypeIsAnything_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevTest::dtor(this as *mut MaglevTest); }
}

/// Allow-list of types we have consciously omitted from the combined types since
/// they are not needed often.
pub static kMissingEntries: rt::Global<unordered_set_u32> = rt::Global::zeroed();

pub unsafe fn start_kMissingEntries() {
    unordered_set_u32::ctor_initializer_list_NodeType(
        kMissingEntries.p(),
        initializer_list::<u32> {
            __begin_: &[
                IntersectType(node_type::kNumberOrOddball, node_type::kAnyHeapObject),
                IntersectType(node_type::kNumberOrBoolean, node_type::kAnyHeapObject),
            ] as *const [NodeType; 2] as *const NodeType,
            __size_: 2,
        },
    );
    rt::at_exit!(kMissingEntries.p());
}

/// The missing node types must be inhabited.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTest_NodeTypeMissingEntriesExist_Test {
    pub base: MaglevTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTest_NodeTypeMissingEntriesExist_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevTest_NodeTypeMissingEntriesExist_Test),
    pub delete: unsafe fn(*mut MaglevTest_NodeTypeMissingEntriesExist_Test),
    pub SetUp: unsafe fn(*mut MaglevTest_NodeTypeMissingEntriesExist_Test),
    pub TearDown: unsafe fn(*mut MaglevTest_NodeTypeMissingEntriesExist_Test),
    pub TestBody: unsafe fn(*mut MaglevTest_NodeTypeMissingEntriesExist_Test),
    pub Setup: unsafe fn(*mut MaglevTest_NodeTypeMissingEntriesExist_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevTest_NodeTypeMissingEntriesExist_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevTest_NodeTypeMissingEntriesExist_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevTest_NodeTypeMissingEntriesExist_Test_vtable {
        destroy: MaglevTest_NodeTypeMissingEntriesExist_Test::dtor,
        delete: |p0| unsafe {
            MaglevTest_NodeTypeMissingEntriesExist_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevTest_NodeTypeMissingEntriesExist_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevTest_NodeTypeMissingEntriesExist_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevTest::ctor(this as *mut MaglevTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevTest_NodeTypeMissingEntriesExist_Test_VTABLE.0.0.slots as *const rt::Table;
        // The missing node types must be inhabited.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut begin_1 = unordered_set_u32::__Cr_begin_aca29(kMissingEntries.p());
        let end_1 = unordered_set_u32::__Cr_end_58833(kMissingEntries.p());
        while __Cr_op_ne_T_T_abc4b::<NodeType, NodeType>(begin_1, end_1) {
            'next: {
                let missing = *begin_1.op_deref();
                if NodeTypeIsNeverStandalone(missing) {
                    break 'next;
                }
                rt::check!(!IsEmptyNodeType(missing), V8_Fatal, c"!IsEmptyNodeType(missing)");
            }
            __hash_const_iterator___hash_node_u32_void_ptr_ptr::op_inc(&raw mut begin_1);
        }
    }
}

pub static MaglevTest_NodeTypeMissingEntriesExist_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MaglevTest_NodeTypeMissingEntriesExist_Test_test_info_() {
    *MaglevTest_NodeTypeMissingEntriesExist_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9032_99032);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NodeTypeMissingEntriesExist".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_MaglevTest(),
            SuiteApiResolver::<MaglevTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                51,
            ),
            SuiteApiResolver::<MaglevTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                51,
            ),
            __Cr_unique_ptr_9032_99032::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MaglevTest_NodeTypeMissingEntriesExist_Test>>(
                    TestFactoryImpl::<MaglevTest_NodeTypeMissingEntriesExist_Test>::internal_new_470cb(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevTest_NodeTypeMissingEntriesExist_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevTest::dtor(this as *mut MaglevTest); }
}

/// Ensure StaticTypeForConstant is consistent with actual objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTest_ConstantNodeTypeApproximationIsConsistent_Test {
    pub base: MaglevTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTest_ConstantNodeTypeApproximationIsConsistent_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevTest_ConstantNodeTypeApproximationIsConsistent_Test),
    pub delete: unsafe fn(*mut MaglevTest_ConstantNodeTypeApproximationIsConsistent_Test),
    pub SetUp: unsafe fn(*mut MaglevTest_ConstantNodeTypeApproximationIsConsistent_Test),
    pub TearDown: unsafe fn(*mut MaglevTest_ConstantNodeTypeApproximationIsConsistent_Test),
    pub TestBody: unsafe fn(*mut MaglevTest_ConstantNodeTypeApproximationIsConsistent_Test),
    pub Setup: unsafe fn(
        *mut MaglevTest_ConstantNodeTypeApproximationIsConsistent_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevTest_ConstantNodeTypeApproximationIsConsistent_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevTest_ConstantNodeTypeApproximationIsConsistent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevTest_ConstantNodeTypeApproximationIsConsistent_Test_vtable {
        destroy: MaglevTest_ConstantNodeTypeApproximationIsConsistent_Test::dtor,
        delete: |p0| unsafe {
            MaglevTest_ConstantNodeTypeApproximationIsConsistent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevTest_ConstantNodeTypeApproximationIsConsistent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevTest_ConstantNodeTypeApproximationIsConsistent_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevTest::ctor(this as *mut MaglevTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevTest_ConstantNodeTypeApproximationIsConsistent_Test_VTABLE.0.0.slots as *const rt::Table;
        // Ensure StaticTypeForConstant is consistent with actual objects.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut idx = root_index::kFirstRoot;
        while idx <= root_index::kLastRoot {
            'next: {
                if idx == root_index::kWasmNull {
                    break 'next;
                }
                let obj = RootsTable::slot(
                    Isolate::roots_table(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(
                        this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
                    )),
                    idx,
                )
                .load_PtrComprCageBase(PtrComprCageBase::new_Isolate_ptr(WithInternalIsolateMixin::<
                    WithContextMixin<TestWithIsolate>,
                >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                    this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
                )));
                if obj.base.ptr() == kNullAddress
                    || !obj.base.IsHeapObject::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>()
                {
                    break 'next;
                }
                let ref_ = MakeRef_HeapObject_Tagged_HeapObject(
                    MaglevTest::broker(this as *mut MaglevTest),
                    Cast_HeapObject_Object_Tagged(obj, SourceLocation::CurrentIfDebug()),
                );
                let t = StaticTypeForConstant(MaglevTest::broker(this as *mut MaglevTest), ref_.base);
                rt::check!(!IsEmptyNodeType(t), V8_Fatal, c"!IsEmptyNodeType(t)");
                for a in rt::values((*kAllNodeTypes.p()).begin(), (*kAllNodeTypes.p()).end()) {
                    if NodeTypeIsNeverStandalone(a) {
                        continue;
                    }
                    let is_instance = IsInstanceOfNodeType(
                        HeapObjectRef::map(&raw const ref_, MaglevTest::broker(this as *mut MaglevTest)),
                        a,
                        MaglevTest::broker(this as *mut MaglevTest),
                    );
                    let is_subtype = NodeTypeIs(t, a, node_type_is_variant::kAllowNone);
                    rt::check!(!is_subtype || is_instance, V8_Fatal, c"is_subtype implies is_instance");
                    rt::check!(is_instance || !is_subtype, V8_Fatal, c"!is_instance implies !is_subtype");
                }
            }
            op_inc(&raw mut idx);
        }
    }
}

pub static MaglevTest_ConstantNodeTypeApproximationIsConsistent_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevTest_ConstantNodeTypeApproximationIsConsistent_Test_test_info_() {
    *MaglevTest_ConstantNodeTypeApproximationIsConsistent_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_29dc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConstantNodeTypeApproximationIsConsistent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_MaglevTest(),
            SuiteApiResolver::<MaglevTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                66,
            ),
            SuiteApiResolver::<MaglevTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                66,
            ),
            unique_ptr_29dc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MaglevTest_ConstantNodeTypeApproximationIsConsistent_Test>,
                >(TestFactoryImpl::<
                    MaglevTest_ConstantNodeTypeApproximationIsConsistent_Test,
                >::internal_new_4db4c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevTest_ConstantNodeTypeApproximationIsConsistent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevTest::dtor(this as *mut MaglevTest); }
}

/// Ensure StaticTypeForMap is consistent with actual maps.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTest_NodeTypeApproximationIsConsistent_Test {
    pub base: MaglevTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTest_NodeTypeApproximationIsConsistent_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevTest_NodeTypeApproximationIsConsistent_Test),
    pub delete: unsafe fn(*mut MaglevTest_NodeTypeApproximationIsConsistent_Test),
    pub SetUp: unsafe fn(*mut MaglevTest_NodeTypeApproximationIsConsistent_Test),
    pub TearDown: unsafe fn(*mut MaglevTest_NodeTypeApproximationIsConsistent_Test),
    pub TestBody: unsafe fn(*mut MaglevTest_NodeTypeApproximationIsConsistent_Test),
    pub Setup:
        unsafe fn(*mut MaglevTest_NodeTypeApproximationIsConsistent_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevTest_NodeTypeApproximationIsConsistent_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevTest_NodeTypeApproximationIsConsistent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevTest_NodeTypeApproximationIsConsistent_Test_vtable {
        destroy: MaglevTest_NodeTypeApproximationIsConsistent_Test::dtor,
        delete: |p0| unsafe {
            MaglevTest_NodeTypeApproximationIsConsistent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevTest_NodeTypeApproximationIsConsistent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevTest_NodeTypeApproximationIsConsistent_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevTest::ctor(this as *mut MaglevTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevTest_NodeTypeApproximationIsConsistent_Test_VTABLE.0.0.slots as *const rt::Table;
        // Ensure StaticTypeForMap is consistent with actual maps.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut idx = root_index::kFirstRoot;
        while idx <= root_index::kLastRoot {
            'next: {
                if idx == root_index::kWasmNull {
                    break 'next;
                }
                let obj = RootsTable::slot(
                    Isolate::roots_table(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(
                        this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
                    )),
                    idx,
                )
                .load_PtrComprCageBase(PtrComprCageBase::new_Isolate_ptr(WithInternalIsolateMixin::<
                    WithContextMixin<TestWithIsolate>,
                >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                    this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
                )));
                if obj.base.ptr() == kNullAddress || !IsMap(obj) {
                    break 'next;
                }
                let map =
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(obj, SourceLocation::CurrentIfDebug());
                let map_ref = MakeRef_Map_Tagged_Map(MaglevTest::broker(this as *mut MaglevTest), map);
                for a in rt::values((*kAllNodeTypes.p()).begin(), (*kAllNodeTypes.p()).end()) {
                    if NodeTypeIsNeverStandalone(a) {
                        continue;
                    }
                    let is_instance = IsInstanceOfNodeType(map_ref, a, MaglevTest::broker(this as *mut MaglevTest));
                    let is_subtype = NodeTypeIs(
                        StaticTypeForMap(map_ref, MaglevTest::broker(this as *mut MaglevTest)),
                        a,
                        node_type_is_variant::kAllowNone,
                    );
                    rt::check!(!is_subtype || is_instance, V8_Fatal, c"is_subtype implies is_instance");
                    rt::check!(is_instance || !is_subtype, V8_Fatal, c"!is_instance implies !is_subtype");
                }
            }
            op_inc(&raw mut idx);
        }
    }
}

pub static MaglevTest_NodeTypeApproximationIsConsistent_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MaglevTest_NodeTypeApproximationIsConsistent_Test_test_info_() {
    *MaglevTest_NodeTypeApproximationIsConsistent_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_05f7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NodeTypeApproximationIsConsistent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_MaglevTest(),
            SuiteApiResolver::<MaglevTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                85,
            ),
            SuiteApiResolver::<MaglevTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                85,
            ),
            unique_ptr_05f7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MaglevTest_NodeTypeApproximationIsConsistent_Test>>(
                    TestFactoryImpl::<MaglevTest_NodeTypeApproximationIsConsistent_Test>::internal_new_85789(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevTest_NodeTypeApproximationIsConsistent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevTest::dtor(this as *mut MaglevTest); }
}

/// Ensure IntersectType is consistent with actual maps.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTest_NodeTypeIntersectIsConsistent_Test {
    pub base: MaglevTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTest_NodeTypeIntersectIsConsistent_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevTest_NodeTypeIntersectIsConsistent_Test),
    pub delete: unsafe fn(*mut MaglevTest_NodeTypeIntersectIsConsistent_Test),
    pub SetUp: unsafe fn(*mut MaglevTest_NodeTypeIntersectIsConsistent_Test),
    pub TearDown: unsafe fn(*mut MaglevTest_NodeTypeIntersectIsConsistent_Test),
    pub TestBody: unsafe fn(*mut MaglevTest_NodeTypeIntersectIsConsistent_Test),
    pub Setup: unsafe fn(*mut MaglevTest_NodeTypeIntersectIsConsistent_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevTest_NodeTypeIntersectIsConsistent_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevTest_NodeTypeIntersectIsConsistent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevTest_NodeTypeIntersectIsConsistent_Test_vtable {
        destroy: MaglevTest_NodeTypeIntersectIsConsistent_Test::dtor,
        delete: |p0| unsafe {
            MaglevTest_NodeTypeIntersectIsConsistent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevTest_NodeTypeIntersectIsConsistent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevTest_NodeTypeIntersectIsConsistent_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevTest::ctor(this as *mut MaglevTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevTest_NodeTypeIntersectIsConsistent_Test_VTABLE.0.0.slots as *const rt::Table;
        // Ensure IntersectType is consistent with actual maps.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut idx = root_index::kFirstRoot;
        while idx <= root_index::kLastRoot {
            'next: {
                if idx == root_index::kWasmNull {
                    break 'next;
                }
                let obj = RootsTable::slot(
                    Isolate::roots_table(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(
                        this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
                    )),
                    idx,
                )
                .load_PtrComprCageBase(PtrComprCageBase::new_Isolate_ptr(WithInternalIsolateMixin::<
                    WithContextMixin<TestWithIsolate>,
                >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                    this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
                )));
                if obj.base.ptr() == kNullAddress || !IsMap(obj) {
                    break 'next;
                }
                let map =
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(obj, SourceLocation::CurrentIfDebug());
                let map_ref = MakeRef_Map_Tagged_Map(MaglevTest::broker(this as *mut MaglevTest), map);
                for a in rt::values((*kAllNodeTypes.p()).begin(), (*kAllNodeTypes.p()).end()) {
                    if NodeTypeIsNeverStandalone(a) {
                        continue;
                    }
                    for b in rt::values((*kAllNodeTypes.p()).begin(), (*kAllNodeTypes.p()).end()) {
                        if NodeTypeIsNeverStandalone(b) {
                            continue;
                        }
                        let combined_type = IntersectType(a, b);
                        let map_is_a = IsInstanceOfNodeType(map_ref, a, MaglevTest::broker(this as *mut MaglevTest));
                        let map_is_b = IsInstanceOfNodeType(map_ref, b, MaglevTest::broker(this as *mut MaglevTest));
                        let is_instance =
                            IsInstanceOfNodeType(map_ref, combined_type, MaglevTest::broker(this as *mut MaglevTest));
                        let _cmp = CmpEQImpl_bool_bool(is_instance, map_is_a && map_is_b);
                        rt::check!(_cmp, V8_Fatal, c"is_instance == map_is_a && map_is_b");
                    }
                }
            }
            op_inc(&raw mut idx);
        }
    }
}

pub static MaglevTest_NodeTypeIntersectIsConsistent_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MaglevTest_NodeTypeIntersectIsConsistent_Test_test_info_() {
    *MaglevTest_NodeTypeIntersectIsConsistent_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c9eb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NodeTypeIntersectIsConsistent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_MaglevTest(),
            SuiteApiResolver::<MaglevTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                104,
            ),
            SuiteApiResolver::<MaglevTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                104,
            ),
            unique_ptr_c9eb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MaglevTest_NodeTypeIntersectIsConsistent_Test>>(
                    TestFactoryImpl::<MaglevTest_NodeTypeIntersectIsConsistent_Test>::internal_new_c1297(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevTest_NodeTypeIntersectIsConsistent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevTest::dtor(this as *mut MaglevTest); }
}

/// Ensure UnionType is consistent with actual maps.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTest_NodeTypeUnionIsConsistent_Test {
    pub base: MaglevTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTest_NodeTypeUnionIsConsistent_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevTest_NodeTypeUnionIsConsistent_Test),
    pub delete: unsafe fn(*mut MaglevTest_NodeTypeUnionIsConsistent_Test),
    pub SetUp: unsafe fn(*mut MaglevTest_NodeTypeUnionIsConsistent_Test),
    pub TearDown: unsafe fn(*mut MaglevTest_NodeTypeUnionIsConsistent_Test),
    pub TestBody: unsafe fn(*mut MaglevTest_NodeTypeUnionIsConsistent_Test),
    pub Setup: unsafe fn(*mut MaglevTest_NodeTypeUnionIsConsistent_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevTest_NodeTypeUnionIsConsistent_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevTest_NodeTypeUnionIsConsistent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevTest_NodeTypeUnionIsConsistent_Test_vtable {
        destroy: MaglevTest_NodeTypeUnionIsConsistent_Test::dtor,
        delete: |p0| unsafe {
            MaglevTest_NodeTypeUnionIsConsistent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevTest_NodeTypeUnionIsConsistent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevTest_NodeTypeUnionIsConsistent_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevTest::ctor(this as *mut MaglevTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevTest_NodeTypeUnionIsConsistent_Test_VTABLE.0.0.slots as *const rt::Table;
        // Ensure UnionType is consistent with actual maps.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut idx = root_index::kFirstRoot;
        while idx <= root_index::kLastRoot {
            'next: {
                if idx == root_index::kWasmNull {
                    break 'next;
                }
                let obj = RootsTable::slot(
                    Isolate::roots_table(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(
                        this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
                    )),
                    idx,
                )
                .load_PtrComprCageBase(PtrComprCageBase::new_Isolate_ptr(WithInternalIsolateMixin::<
                    WithContextMixin<TestWithIsolate>,
                >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                    this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
                )));
                if obj.base.ptr() == kNullAddress || !IsMap(obj) {
                    break 'next;
                }
                let map =
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(obj, SourceLocation::CurrentIfDebug());
                let map_ref = MakeRef_Map_Tagged_Map(MaglevTest::broker(this as *mut MaglevTest), map);
                for a in rt::values((*kAllNodeTypes.p()).begin(), (*kAllNodeTypes.p()).end()) {
                    if NodeTypeIsNeverStandalone(a) {
                        continue;
                    }
                    for b in rt::values((*kAllNodeTypes.p()).begin(), (*kAllNodeTypes.p()).end()) {
                        if NodeTypeIsNeverStandalone(b) {
                            continue;
                        }
                        let join_type = UnionType(a, b);
                        let map_is_a = IsInstanceOfNodeType(map_ref, a, MaglevTest::broker(this as *mut MaglevTest));
                        let map_is_b = IsInstanceOfNodeType(map_ref, b, MaglevTest::broker(this as *mut MaglevTest));
                        rt::check!(
                            !(map_is_a || map_is_b)
                                || IsInstanceOfNodeType(
                                    map_ref,
                                    join_type,
                                    MaglevTest::broker(this as *mut MaglevTest)
                                ),
                            V8_Fatal,
                            c"map_is_a || map_is_b implies IsInstanceOfNodeType(map_ref, join_type, broker())"
                        );
                        rt::check!(
                            IsInstanceOfNodeType(map_ref, join_type, MaglevTest::broker(this as *mut MaglevTest))
                                || !(map_is_a && map_is_b),
                            V8_Fatal,
                            c"!IsInstanceOfNodeType(map_ref, join_type, broker()) implies !(map_is_a && map_is_b)"
                        );
                    }
                }
            }
            op_inc(&raw mut idx);
        }
    }
}

pub static MaglevTest_NodeTypeUnionIsConsistent_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MaglevTest_NodeTypeUnionIsConsistent_Test_test_info_() {
    *MaglevTest_NodeTypeUnionIsConsistent_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_9408);
            <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"NodeTypeUnionIsConsistent".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_MaglevTest(),
                SuiteApiResolver::<MaglevTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                    130,
                ),
                SuiteApiResolver::<MaglevTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                    130,
                ),
                unique_ptr_9408::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<MaglevTest_NodeTypeUnionIsConsistent_Test>>(
                        TestFactoryImpl::<MaglevTest_NodeTypeUnionIsConsistent_Test>::internal_new_6a305(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl MaglevTest_NodeTypeUnionIsConsistent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevTest::dtor(this as *mut MaglevTest); }
}

/// Ensure that we can never get a NodeTypeIsNeverStandalone violation with
/// a CombineType.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTest_CombinationsOfCombinedNodeTypesAreAllowed_Test {
    pub base: MaglevTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevTest_CombinationsOfCombinedNodeTypesAreAllowed_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevTest_CombinationsOfCombinedNodeTypesAreAllowed_Test),
    pub delete: unsafe fn(*mut MaglevTest_CombinationsOfCombinedNodeTypesAreAllowed_Test),
    pub SetUp: unsafe fn(*mut MaglevTest_CombinationsOfCombinedNodeTypesAreAllowed_Test),
    pub TearDown: unsafe fn(*mut MaglevTest_CombinationsOfCombinedNodeTypesAreAllowed_Test),
    pub TestBody: unsafe fn(*mut MaglevTest_CombinationsOfCombinedNodeTypesAreAllowed_Test),
    pub Setup: unsafe fn(
        *mut MaglevTest_CombinationsOfCombinedNodeTypesAreAllowed_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevTest_CombinationsOfCombinedNodeTypesAreAllowed_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevTest_CombinationsOfCombinedNodeTypesAreAllowed_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevTest_CombinationsOfCombinedNodeTypesAreAllowed_Test_vtable {
        destroy: MaglevTest_CombinationsOfCombinedNodeTypesAreAllowed_Test::dtor,
        delete: |p0| unsafe {
            MaglevTest_CombinationsOfCombinedNodeTypesAreAllowed_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevTest_CombinationsOfCombinedNodeTypesAreAllowed_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevTest_CombinationsOfCombinedNodeTypesAreAllowed_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevTest::ctor(this as *mut MaglevTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevTest_CombinationsOfCombinedNodeTypesAreAllowed_Test_VTABLE.0.0.slots as *const rt::Table;
        // Ensure that we can never get a NodeTypeIsNeverStandalone violation with
        // a CombineType.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for a in rt::values((*kAllNodeTypes.p()).begin(), (*kAllNodeTypes.p()).end()) {
            if NodeTypeIsNeverStandalone(a) {
                continue;
            }
            for b in rt::values((*kAllNodeTypes.p()).begin(), (*kAllNodeTypes.p()).end()) {
                if NodeTypeIsNeverStandalone(b) {
                    continue;
                }
                let combined_type = IntersectType(a, b);
                rt::check!(
                    !NodeTypeIsNeverStandalone(combined_type),
                    V8_Fatal,
                    c"!NodeTypeIsNeverStandalone(combined_type)"
                );
            }
        }
    }
}

pub static MaglevTest_CombinationsOfCombinedNodeTypesAreAllowed_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevTest_CombinationsOfCombinedNodeTypesAreAllowed_Test_test_info_() {
    *MaglevTest_CombinationsOfCombinedNodeTypesAreAllowed_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7948);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombinationsOfCombinedNodeTypesAreAllowed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_MaglevTest(),
            SuiteApiResolver::<MaglevTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                156,
            ),
            SuiteApiResolver::<MaglevTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/node-type-unittest.cc".as_ptr(),
                156,
            ),
            unique_ptr_7948::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MaglevTest_CombinationsOfCombinedNodeTypesAreAllowed_Test>,
                >(TestFactoryImpl::<
                    MaglevTest_CombinationsOfCombinedNodeTypesAreAllowed_Test,
                >::internal_new_3f485());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevTest_CombinationsOfCombinedNodeTypesAreAllowed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevTest::dtor(this as *mut MaglevTest); }
}
