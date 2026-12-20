// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-node-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_fe84_3fe84, make_unique_T_712, unique_ptr_0966, unique_ptr_0eef, unique_ptr_2a37, unique_ptr_d0b3,
    unique_ptr_ed05, unique_ptr_ed81, unique_ptr_f96f,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{
    V8_Fatal, base_CmpEQImpl_T_T_424_3247d, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_88ed3,
};
use crate::src::interpreter::bytecode_node::BytecodeNode;
use crate::src::interpreter::bytecode_source_info::BytecodeSourceInfo;
use crate::src::interpreter::bytecodes::bytecode;
use crate::test_::unittests::copies::src::base::logging::{
    CmpEQImpl_BytecodeNode_ref_d324, CmpNEImpl_BytecodeNode_ref_01be,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithIsolateAndZone;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithInternalIsolateMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithIsolateAndZone, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTest_Constructor1_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTest_Constructor1_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeNodeTest_Constructor1_Test),
    pub delete: unsafe fn(*mut BytecodeNodeTest_Constructor1_Test),
    pub SetUp: unsafe fn(*mut BytecodeNodeTest_Constructor1_Test),
    pub TearDown: unsafe fn(*mut BytecodeNodeTest_Constructor1_Test),
    pub TestBody: unsafe fn(*mut BytecodeNodeTest_Constructor1_Test),
    pub Setup: unsafe fn(*mut BytecodeNodeTest_Constructor1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeNodeTest_Constructor1_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeNodeTest_Constructor1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeNodeTest_Constructor1_Test_vtable {
        destroy: BytecodeNodeTest_Constructor1_Test::dtor,
        delete: |p0| unsafe {
            BytecodeNodeTest_Constructor1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeNodeTest_Constructor1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeNodeTest_Constructor1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BytecodeNodeTest_Constructor1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let node = BytecodeNode::new(bytecode::kLdaZero, &mut BytecodeSourceInfo::new());
        let _cmp = base_CmpEQImpl_T_T_424_3247d(BytecodeNode::bytecode(&raw const node), bytecode::kLdaZero);
        rt::check!(_cmp, V8_Fatal, c"node.bytecode() == Bytecode::kLdaZero");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(BytecodeNode::operand_count(&raw const node), 0);
        rt::check!(_cmp, V8_Fatal, c"node.operand_count() == 0");
        rt::check!(
            !BytecodeSourceInfo::is_valid(BytecodeNode::source_info(&raw const node)),
            V8_Fatal,
            c"!node.source_info().is_valid()"
        );
    }
}

pub static BytecodeNodeTest_Constructor1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeNodeTest_Constructor1_Test_test_info_() {
    *BytecodeNodeTest_Constructor1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ed81);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeNodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Constructor1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    16,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                16,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                16,
            ),
            unique_ptr_ed81::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeNodeTest_Constructor1_Test>>(TestFactoryImpl::<
                    BytecodeNodeTest_Constructor1_Test,
                >::internal_new_9600d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeNodeTest_Constructor1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTest_Constructor2_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTest_Constructor2_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeNodeTest_Constructor2_Test),
    pub delete: unsafe fn(*mut BytecodeNodeTest_Constructor2_Test),
    pub SetUp: unsafe fn(*mut BytecodeNodeTest_Constructor2_Test),
    pub TearDown: unsafe fn(*mut BytecodeNodeTest_Constructor2_Test),
    pub TestBody: unsafe fn(*mut BytecodeNodeTest_Constructor2_Test),
    pub Setup: unsafe fn(*mut BytecodeNodeTest_Constructor2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeNodeTest_Constructor2_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeNodeTest_Constructor2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeNodeTest_Constructor2_Test_vtable {
        destroy: BytecodeNodeTest_Constructor2_Test::dtor,
        delete: |p0| unsafe {
            BytecodeNodeTest_Constructor2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeNodeTest_Constructor2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeNodeTest_Constructor2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BytecodeNodeTest_Constructor2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let operands: [u32; 1] = [0x11];
        rt::local!(node, BytecodeNode);
        BytecodeNode::ctor(node, bytecode::kJumpIfTrue, operands[0], &mut BytecodeSourceInfo::new());
        let _cmp = base_CmpEQImpl_T_T_424_3247d(BytecodeNode::bytecode(node), bytecode::kJumpIfTrue);
        rt::check!(_cmp, V8_Fatal, c"node.bytecode() == Bytecode::kJumpIfTrue");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(BytecodeNode::operand_count(node), 1);
        rt::check!(_cmp, V8_Fatal, c"node.operand_count() == 1");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(BytecodeNode::operand(node, 0), operands[0]);
        rt::check!(_cmp, V8_Fatal, c"node.operand(0) == operands[0]");
        rt::check!(
            !BytecodeSourceInfo::is_valid(BytecodeNode::source_info(node)),
            V8_Fatal,
            c"!node.source_info().is_valid()"
        );
    }
}

pub static BytecodeNodeTest_Constructor2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeNodeTest_Constructor2_Test_test_info_() {
    *BytecodeNodeTest_Constructor2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ed05);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeNodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Constructor2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    23,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                23,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                23,
            ),
            unique_ptr_ed05::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeNodeTest_Constructor2_Test>>(TestFactoryImpl::<
                    BytecodeNodeTest_Constructor2_Test,
                >::internal_new_66475(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeNodeTest_Constructor2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTest_Constructor3_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTest_Constructor3_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeNodeTest_Constructor3_Test),
    pub delete: unsafe fn(*mut BytecodeNodeTest_Constructor3_Test),
    pub SetUp: unsafe fn(*mut BytecodeNodeTest_Constructor3_Test),
    pub TearDown: unsafe fn(*mut BytecodeNodeTest_Constructor3_Test),
    pub TestBody: unsafe fn(*mut BytecodeNodeTest_Constructor3_Test),
    pub Setup: unsafe fn(*mut BytecodeNodeTest_Constructor3_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeNodeTest_Constructor3_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeNodeTest_Constructor3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeNodeTest_Constructor3_Test_vtable {
        destroy: BytecodeNodeTest_Constructor3_Test::dtor,
        delete: |p0| unsafe {
            BytecodeNodeTest_Constructor3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeNodeTest_Constructor3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeNodeTest_Constructor3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BytecodeNodeTest_Constructor3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let operands: [u32; 2] = [0x11, 0x22];
        rt::local!(node, BytecodeNode);
        BytecodeNode::ctor_Bytecode_u32_u32_BytecodeSourceInfo(
            node,
            bytecode::kLdaGlobal,
            operands[0],
            operands[1],
            &mut BytecodeSourceInfo::new(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_3247d(BytecodeNode::bytecode(node), bytecode::kLdaGlobal);
        rt::check!(_cmp, V8_Fatal, c"node.bytecode() == Bytecode::kLdaGlobal");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(BytecodeNode::operand_count(node), 2);
        rt::check!(_cmp, V8_Fatal, c"node.operand_count() == 2");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(BytecodeNode::operand(node, 0), operands[0]);
        rt::check!(_cmp, V8_Fatal, c"node.operand(0) == operands[0]");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(BytecodeNode::operand(node, 1), operands[1]);
        rt::check!(_cmp, V8_Fatal, c"node.operand(1) == operands[1]");
        rt::check!(
            !BytecodeSourceInfo::is_valid(BytecodeNode::source_info(node)),
            V8_Fatal,
            c"!node.source_info().is_valid()"
        );
    }
}

pub static BytecodeNodeTest_Constructor3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeNodeTest_Constructor3_Test_test_info_() {
    *BytecodeNodeTest_Constructor3_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0966);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeNodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Constructor3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    32,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                32,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                32,
            ),
            unique_ptr_0966::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeNodeTest_Constructor3_Test>>(TestFactoryImpl::<
                    BytecodeNodeTest_Constructor3_Test,
                >::internal_new_c54a1(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeNodeTest_Constructor3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTest_Constructor4_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTest_Constructor4_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeNodeTest_Constructor4_Test),
    pub delete: unsafe fn(*mut BytecodeNodeTest_Constructor4_Test),
    pub SetUp: unsafe fn(*mut BytecodeNodeTest_Constructor4_Test),
    pub TearDown: unsafe fn(*mut BytecodeNodeTest_Constructor4_Test),
    pub TestBody: unsafe fn(*mut BytecodeNodeTest_Constructor4_Test),
    pub Setup: unsafe fn(*mut BytecodeNodeTest_Constructor4_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeNodeTest_Constructor4_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeNodeTest_Constructor4_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeNodeTest_Constructor4_Test_vtable {
        destroy: BytecodeNodeTest_Constructor4_Test::dtor,
        delete: |p0| unsafe {
            BytecodeNodeTest_Constructor4_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeNodeTest_Constructor4_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeNodeTest_Constructor4_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BytecodeNodeTest_Constructor4_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let operands: [u32; 3] = [0x11, 0x22, 0x33];
        rt::local!(node, BytecodeNode);
        BytecodeNode::ctor_Bytecode_u32_u32_u32_BytecodeSourceInfo(
            node,
            bytecode::kGetNamedProperty,
            operands[0],
            operands[1],
            operands[2],
            &mut BytecodeSourceInfo::new(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(BytecodeNode::operand_count(node), 3);
        rt::check!(_cmp, V8_Fatal, c"node.operand_count() == 3");
        let _cmp = base_CmpEQImpl_T_T_424_3247d(BytecodeNode::bytecode(node), bytecode::kGetNamedProperty);
        rt::check!(_cmp, V8_Fatal, c"node.bytecode() == Bytecode::kGetNamedProperty");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(BytecodeNode::operand(node, 0), operands[0]);
        rt::check!(_cmp, V8_Fatal, c"node.operand(0) == operands[0]");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(BytecodeNode::operand(node, 1), operands[1]);
        rt::check!(_cmp, V8_Fatal, c"node.operand(1) == operands[1]");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(BytecodeNode::operand(node, 2), operands[2]);
        rt::check!(_cmp, V8_Fatal, c"node.operand(2) == operands[2]");
        rt::check!(
            !BytecodeSourceInfo::is_valid(BytecodeNode::source_info(node)),
            V8_Fatal,
            c"!node.source_info().is_valid()"
        );
    }
}

pub static BytecodeNodeTest_Constructor4_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeNodeTest_Constructor4_Test_test_info_() {
    *BytecodeNodeTest_Constructor4_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_fe84_3fe84);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeNodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Constructor4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    42,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                42,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                42,
            ),
            __Cr_unique_ptr_fe84_3fe84::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeNodeTest_Constructor4_Test>>(TestFactoryImpl::<
                    BytecodeNodeTest_Constructor4_Test,
                >::internal_new_e0051(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeNodeTest_Constructor4_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTest_Constructor5_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTest_Constructor5_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeNodeTest_Constructor5_Test),
    pub delete: unsafe fn(*mut BytecodeNodeTest_Constructor5_Test),
    pub SetUp: unsafe fn(*mut BytecodeNodeTest_Constructor5_Test),
    pub TearDown: unsafe fn(*mut BytecodeNodeTest_Constructor5_Test),
    pub TestBody: unsafe fn(*mut BytecodeNodeTest_Constructor5_Test),
    pub Setup: unsafe fn(*mut BytecodeNodeTest_Constructor5_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeNodeTest_Constructor5_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeNodeTest_Constructor5_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeNodeTest_Constructor5_Test_vtable {
        destroy: BytecodeNodeTest_Constructor5_Test::dtor,
        delete: |p0| unsafe {
            BytecodeNodeTest_Constructor5_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeNodeTest_Constructor5_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeNodeTest_Constructor5_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BytecodeNodeTest_Constructor5_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let operands: [u32; 4] = [0x71, 0xA5, 0x5A, 0xFC];
        rt::local!(node, BytecodeNode);
        BytecodeNode::ctor_Bytecode_u32_u32_u32_u32_BytecodeSourceInfo(
            node,
            bytecode::kForInNext,
            operands[0],
            operands[1],
            operands[2],
            operands[3],
            &mut BytecodeSourceInfo::new(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(BytecodeNode::operand_count(node), 4);
        rt::check!(_cmp, V8_Fatal, c"node.operand_count() == 4");
        let _cmp = base_CmpEQImpl_T_T_424_3247d(BytecodeNode::bytecode(node), bytecode::kForInNext);
        rt::check!(_cmp, V8_Fatal, c"node.bytecode() == Bytecode::kForInNext");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(BytecodeNode::operand(node, 0), operands[0]);
        rt::check!(_cmp, V8_Fatal, c"node.operand(0) == operands[0]");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(BytecodeNode::operand(node, 1), operands[1]);
        rt::check!(_cmp, V8_Fatal, c"node.operand(1) == operands[1]");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(BytecodeNode::operand(node, 2), operands[2]);
        rt::check!(_cmp, V8_Fatal, c"node.operand(2) == operands[2]");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(BytecodeNode::operand(node, 3), operands[3]);
        rt::check!(_cmp, V8_Fatal, c"node.operand(3) == operands[3]");
        rt::check!(
            !BytecodeSourceInfo::is_valid(BytecodeNode::source_info(node)),
            V8_Fatal,
            c"!node.source_info().is_valid()"
        );
    }
}

pub static BytecodeNodeTest_Constructor5_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeNodeTest_Constructor5_Test_test_info_() {
    *BytecodeNodeTest_Constructor5_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2a37);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeNodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Constructor5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    54,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                54,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                54,
            ),
            unique_ptr_2a37::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeNodeTest_Constructor5_Test>>(TestFactoryImpl::<
                    BytecodeNodeTest_Constructor5_Test,
                >::internal_new_b80a7(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeNodeTest_Constructor5_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTest_Equality_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTest_Equality_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeNodeTest_Equality_Test),
    pub delete: unsafe fn(*mut BytecodeNodeTest_Equality_Test),
    pub SetUp: unsafe fn(*mut BytecodeNodeTest_Equality_Test),
    pub TearDown: unsafe fn(*mut BytecodeNodeTest_Equality_Test),
    pub TestBody: unsafe fn(*mut BytecodeNodeTest_Equality_Test),
    pub Setup: unsafe fn(*mut BytecodeNodeTest_Equality_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeNodeTest_Equality_Test_VTABLE: rt::Const<(rt::VTable<BytecodeNodeTest_Equality_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeNodeTest_Equality_Test_vtable {
            destroy: BytecodeNodeTest_Equality_Test::dtor,
            delete: |p0| unsafe {
                BytecodeNodeTest_Equality_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: BytecodeNodeTest_Equality_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BytecodeNodeTest_Equality_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BytecodeNodeTest_Equality_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let operands: [u32; 4] = [0x71, 0xA5, 0x5A, 0xFC];
        rt::local!(node, BytecodeNode);
        BytecodeNode::ctor_Bytecode_u32_u32_u32_u32_BytecodeSourceInfo(
            node,
            bytecode::kForInNext,
            operands[0],
            operands[1],
            operands[2],
            operands[3],
            &mut BytecodeSourceInfo::new(),
        );
        let _cmp = CmpEQImpl_BytecodeNode_ref_d324(node, node);
        rt::check!(_cmp, V8_Fatal, c"node == node");
        rt::local!(other, BytecodeNode);
        BytecodeNode::ctor_Bytecode_u32_u32_u32_u32_BytecodeSourceInfo(
            other,
            bytecode::kForInNext,
            operands[0],
            operands[1],
            operands[2],
            operands[3],
            &mut BytecodeSourceInfo::new(),
        );
        let _cmp = CmpEQImpl_BytecodeNode_ref_d324(node, other);
        rt::check!(_cmp, V8_Fatal, c"node == other");
    }
}

pub static BytecodeNodeTest_Equality_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeNodeTest_Equality_Test_test_info_() {
    *BytecodeNodeTest_Equality_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0eef);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeNodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Equality".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    67,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                67,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                67,
            ),
            unique_ptr_0eef::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeNodeTest_Equality_Test>>(TestFactoryImpl::<
                    BytecodeNodeTest_Equality_Test,
                >::internal_new_ed836(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeNodeTest_Equality_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTest_EqualityWithSourceInfo_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTest_EqualityWithSourceInfo_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeNodeTest_EqualityWithSourceInfo_Test),
    pub delete: unsafe fn(*mut BytecodeNodeTest_EqualityWithSourceInfo_Test),
    pub SetUp: unsafe fn(*mut BytecodeNodeTest_EqualityWithSourceInfo_Test),
    pub TearDown: unsafe fn(*mut BytecodeNodeTest_EqualityWithSourceInfo_Test),
    pub TestBody: unsafe fn(*mut BytecodeNodeTest_EqualityWithSourceInfo_Test),
    pub Setup: unsafe fn(*mut BytecodeNodeTest_EqualityWithSourceInfo_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeNodeTest_EqualityWithSourceInfo_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeNodeTest_EqualityWithSourceInfo_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeNodeTest_EqualityWithSourceInfo_Test_vtable {
        destroy: BytecodeNodeTest_EqualityWithSourceInfo_Test::dtor,
        delete: |p0| unsafe {
            BytecodeNodeTest_EqualityWithSourceInfo_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeNodeTest_EqualityWithSourceInfo_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeNodeTest_EqualityWithSourceInfo_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BytecodeNodeTest_EqualityWithSourceInfo_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let operands: [u32; 4] = [0x71, 0xA5, 0x5A, 0xFC];
        let first_source_info = BytecodeSourceInfo::new_i32(3, true, true);
        rt::local!(node, BytecodeNode);
        BytecodeNode::ctor_Bytecode_u32_u32_u32_u32_BytecodeSourceInfo(
            node,
            bytecode::kForInNext,
            operands[0],
            operands[1],
            operands[2],
            operands[3],
            &mut { first_source_info },
        );
        let _cmp = CmpEQImpl_BytecodeNode_ref_d324(node, node);
        rt::check!(_cmp, V8_Fatal, c"node == node");
        let second_source_info = BytecodeSourceInfo::new_i32(3, true, true);
        rt::local!(other, BytecodeNode);
        BytecodeNode::ctor_Bytecode_u32_u32_u32_u32_BytecodeSourceInfo(
            other,
            bytecode::kForInNext,
            operands[0],
            operands[1],
            operands[2],
            operands[3],
            &mut { second_source_info },
        );
        let _cmp = CmpEQImpl_BytecodeNode_ref_d324(node, other);
        rt::check!(_cmp, V8_Fatal, c"node == other");
    }
}

pub static BytecodeNodeTest_EqualityWithSourceInfo_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeNodeTest_EqualityWithSourceInfo_Test_test_info_() {
    *BytecodeNodeTest_EqualityWithSourceInfo_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d0b3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeNodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EqualityWithSourceInfo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    77,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                77,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                77,
            ),
            unique_ptr_d0b3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeNodeTest_EqualityWithSourceInfo_Test>>(
                    TestFactoryImpl::<BytecodeNodeTest_EqualityWithSourceInfo_Test>::internal_new_f5abc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeNodeTest_EqualityWithSourceInfo_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTest_NoEqualityWithDifferentSourceInfo_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTest_NoEqualityWithDifferentSourceInfo_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeNodeTest_NoEqualityWithDifferentSourceInfo_Test),
    pub delete: unsafe fn(*mut BytecodeNodeTest_NoEqualityWithDifferentSourceInfo_Test),
    pub SetUp: unsafe fn(*mut BytecodeNodeTest_NoEqualityWithDifferentSourceInfo_Test),
    pub TearDown: unsafe fn(*mut BytecodeNodeTest_NoEqualityWithDifferentSourceInfo_Test),
    pub TestBody: unsafe fn(*mut BytecodeNodeTest_NoEqualityWithDifferentSourceInfo_Test),
    pub Setup: unsafe fn(
        *mut BytecodeNodeTest_NoEqualityWithDifferentSourceInfo_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeNodeTest_NoEqualityWithDifferentSourceInfo_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeNodeTest_NoEqualityWithDifferentSourceInfo_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeNodeTest_NoEqualityWithDifferentSourceInfo_Test_vtable {
        destroy: BytecodeNodeTest_NoEqualityWithDifferentSourceInfo_Test::dtor,
        delete: |p0| unsafe {
            BytecodeNodeTest_NoEqualityWithDifferentSourceInfo_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeNodeTest_NoEqualityWithDifferentSourceInfo_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeNodeTest_NoEqualityWithDifferentSourceInfo_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BytecodeNodeTest_NoEqualityWithDifferentSourceInfo_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let operands: [u32; 4] = [0x71, 0xA5, 0x5A, 0xFC];
        let source_info = BytecodeSourceInfo::new_i32(77, true, true);
        rt::local!(node, BytecodeNode);
        BytecodeNode::ctor_Bytecode_u32_u32_u32_u32_BytecodeSourceInfo(
            node,
            bytecode::kForInNext,
            operands[0],
            operands[1],
            operands[2],
            operands[3],
            &mut { source_info },
        );
        rt::local!(other, BytecodeNode);
        BytecodeNode::ctor_Bytecode_u32_u32_u32_u32_BytecodeSourceInfo(
            other,
            bytecode::kForInNext,
            operands[0],
            operands[1],
            operands[2],
            operands[3],
            &mut BytecodeSourceInfo::new(),
        );
        let _cmp = CmpNEImpl_BytecodeNode_ref_01be(node, other);
        rt::check!(_cmp, V8_Fatal, c"node != other");
    }
}

pub static BytecodeNodeTest_NoEqualityWithDifferentSourceInfo_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeNodeTest_NoEqualityWithDifferentSourceInfo_Test_test_info_() {
    *BytecodeNodeTest_NoEqualityWithDifferentSourceInfo_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f96f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeNodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoEqualityWithDifferentSourceInfo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                89,
            ),
            unique_ptr_f96f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeNodeTest_NoEqualityWithDifferentSourceInfo_Test>>(
                    TestFactoryImpl::<BytecodeNodeTest_NoEqualityWithDifferentSourceInfo_Test>::internal_new_60620(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeNodeTest_NoEqualityWithDifferentSourceInfo_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}
