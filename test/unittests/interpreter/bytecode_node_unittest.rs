// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-node-unittest.cc

use crate::lib::memory::{
    UniquePtrBytecodeNodeTestConstructor1Test, UniquePtrBytecodeNodeTestConstructor2Test,
    UniquePtrBytecodeNodeTestConstructor3Test, UniquePtrBytecodeNodeTestConstructor4Test,
    UniquePtrBytecodeNodeTestConstructor5Test, UniquePtrBytecodeNodeTestEqualityTest,
    UniquePtrBytecodeNodeTestEqualityWithSourceInfoTest,
    UniquePtrBytecodeNodeTestNoEqualityWithDifferentSourceInfoTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{check, check_eq, check_eq_2, cmp_eq_impl_8, cmp_ne_impl, v8_fatal};
use crate::src::copies::base::logging::cmp_eq_impl_bytecode;
use crate::src::interpreter::bytecode_node::BytecodeNode;
use crate::src::interpreter::bytecode_source_info::BytecodeSourceInfo;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_and_zone;
use crate::test_::unittests::test_utils::WithZoneMixinTestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTestConstructor1Test {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BytecodeNodeTestConstructor1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let node = BytecodeNode::new(Bytecode::LdaZero, &mut BytecodeSourceInfo::new());
        let _cmp = cmp_eq_impl_bytecode(BytecodeNode::bytecode(&raw const node), Bytecode::LdaZero);
        rt::check!(_cmp, v8_fatal, c"node.bytecode() == Bytecode::kLdaZero");
        check_eq!(BytecodeNode::operand_count(&raw const node), 0, c"node.operand_count() == 0");
        check!(
            !BytecodeSourceInfo::is_valid(BytecodeNode::source_info(&raw const node)),
            c"!node.source_info().is_valid()"
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeNodeTestConstructor1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeNodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Constructor1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                16,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                16,
            ),
            UniquePtrBytecodeNodeTestConstructor1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeNodeTestConstructor1Test>>(
                    TestFactoryImplVtable::<BytecodeNodeTestConstructor1Test>::new_bytecode_node_test_constructor1_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeNodeTestConstructor1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_NODE_TEST_CONSTRUCTOR1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTestConstructor1TestVtable {
    pub destroy: unsafe fn(*mut BytecodeNodeTestConstructor1Test),
    pub delete: unsafe fn(*mut BytecodeNodeTestConstructor1Test),
    pub set_up: unsafe fn(*mut BytecodeNodeTestConstructor1Test),
    pub tear_down: unsafe fn(*mut BytecodeNodeTestConstructor1Test),
    pub test_body: unsafe fn(*mut BytecodeNodeTestConstructor1Test),
    pub setup: unsafe fn(*mut BytecodeNodeTestConstructor1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_NODE_TEST_CONSTRUCTOR1_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeNodeTestConstructor1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeNodeTestConstructor1TestVtable {
        destroy: BytecodeNodeTestConstructor1Test::destroy,
        delete: |p0| unsafe {
            BytecodeNodeTestConstructor1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeNodeTestConstructor1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTestConstructor2Test {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BytecodeNodeTestConstructor2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let operands: [u32; 1] = [0x11];
        rt::local!(node = BytecodeNode::construct(Bytecode::JumpIfTrue, operands[0], &mut BytecodeSourceInfo::new()));
        let _cmp = cmp_eq_impl_bytecode(BytecodeNode::bytecode(node), Bytecode::JumpIfTrue);
        rt::check!(_cmp, v8_fatal, c"node.bytecode() == Bytecode::kJumpIfTrue");
        check_eq!(BytecodeNode::operand_count(node), 1, c"node.operand_count() == 1");
        check_eq_2!(BytecodeNode::operand(node, 0), operands[0], c"node.operand(0) == operands[0]");
        check!(!BytecodeSourceInfo::is_valid(BytecodeNode::source_info(node)), c"!node.source_info().is_valid()");
    }
}

pub static BYTECODE_NODE_TEST_CONSTRUCTOR2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytecode_node_test_constructor2_test_test_info() {
    *BYTECODE_NODE_TEST_CONSTRUCTOR2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeNodeTestConstructor2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeNodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Constructor2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                23,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                23,
            ),
            UniquePtrBytecodeNodeTestConstructor2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeNodeTestConstructor2Test>>(
                    TestFactoryImplVtable::<BytecodeNodeTestConstructor2Test>::new_bytecode_node_test_constructor2_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeNodeTestConstructor2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_NODE_TEST_CONSTRUCTOR2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTestConstructor2TestVtable {
    pub destroy: unsafe fn(*mut BytecodeNodeTestConstructor2Test),
    pub delete: unsafe fn(*mut BytecodeNodeTestConstructor2Test),
    pub set_up: unsafe fn(*mut BytecodeNodeTestConstructor2Test),
    pub tear_down: unsafe fn(*mut BytecodeNodeTestConstructor2Test),
    pub test_body: unsafe fn(*mut BytecodeNodeTestConstructor2Test),
    pub setup: unsafe fn(*mut BytecodeNodeTestConstructor2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_NODE_TEST_CONSTRUCTOR2_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeNodeTestConstructor2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeNodeTestConstructor2TestVtable {
        destroy: BytecodeNodeTestConstructor2Test::destroy,
        delete: |p0| unsafe {
            BytecodeNodeTestConstructor2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeNodeTestConstructor2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTestConstructor3Test {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BytecodeNodeTestConstructor3Test {
    pub unsafe fn test_body(this: *mut Self) {
        let operands: [u32; 2] = [0x11, 0x22];
        rt::local!(
            node = BytecodeNode::construct_with_operand1(
                Bytecode::LdaGlobal,
                operands[0],
                operands[1],
                &mut BytecodeSourceInfo::new()
            )
        );
        let _cmp = cmp_eq_impl_bytecode(BytecodeNode::bytecode(node), Bytecode::LdaGlobal);
        rt::check!(_cmp, v8_fatal, c"node.bytecode() == Bytecode::kLdaGlobal");
        check_eq!(BytecodeNode::operand_count(node), 2, c"node.operand_count() == 2");
        check_eq_2!(BytecodeNode::operand(node, 0), operands[0], c"node.operand(0) == operands[0]");
        check_eq_2!(BytecodeNode::operand(node, 1), operands[1], c"node.operand(1) == operands[1]");
        check!(!BytecodeSourceInfo::is_valid(BytecodeNode::source_info(node)), c"!node.source_info().is_valid()");
    }
}

pub static BYTECODE_NODE_TEST_CONSTRUCTOR3_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytecode_node_test_constructor3_test_test_info() {
    *BYTECODE_NODE_TEST_CONSTRUCTOR3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeNodeTestConstructor3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeNodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Constructor3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                32,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                32,
            ),
            UniquePtrBytecodeNodeTestConstructor3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeNodeTestConstructor3Test>>(
                    TestFactoryImplVtable::<BytecodeNodeTestConstructor3Test>::new_bytecode_node_test_constructor3_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeNodeTestConstructor3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_NODE_TEST_CONSTRUCTOR3_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTestConstructor3TestVtable {
    pub destroy: unsafe fn(*mut BytecodeNodeTestConstructor3Test),
    pub delete: unsafe fn(*mut BytecodeNodeTestConstructor3Test),
    pub set_up: unsafe fn(*mut BytecodeNodeTestConstructor3Test),
    pub tear_down: unsafe fn(*mut BytecodeNodeTestConstructor3Test),
    pub test_body: unsafe fn(*mut BytecodeNodeTestConstructor3Test),
    pub setup: unsafe fn(*mut BytecodeNodeTestConstructor3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_NODE_TEST_CONSTRUCTOR3_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeNodeTestConstructor3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeNodeTestConstructor3TestVtable {
        destroy: BytecodeNodeTestConstructor3Test::destroy,
        delete: |p0| unsafe {
            BytecodeNodeTestConstructor3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeNodeTestConstructor3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTestConstructor4Test {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BytecodeNodeTestConstructor4Test {
    pub unsafe fn test_body(this: *mut Self) {
        let operands: [u32; 3] = [0x11, 0x22, 0x33];
        rt::local!(
            node = BytecodeNode::construct_with_operand1_and_operand2(
                Bytecode::GetNamedProperty,
                operands[0],
                operands[1],
                operands[2],
                &mut BytecodeSourceInfo::new()
            )
        );
        check_eq!(BytecodeNode::operand_count(node), 3, c"node.operand_count() == 3");
        let _cmp = cmp_eq_impl_bytecode(BytecodeNode::bytecode(node), Bytecode::GetNamedProperty);
        rt::check!(_cmp, v8_fatal, c"node.bytecode() == Bytecode::kGetNamedProperty");
        check_eq_2!(BytecodeNode::operand(node, 0), operands[0], c"node.operand(0) == operands[0]");
        check_eq_2!(BytecodeNode::operand(node, 1), operands[1], c"node.operand(1) == operands[1]");
        check_eq_2!(BytecodeNode::operand(node, 2), operands[2], c"node.operand(2) == operands[2]");
        check!(!BytecodeSourceInfo::is_valid(BytecodeNode::source_info(node)), c"!node.source_info().is_valid()");
    }
}

pub static BYTECODE_NODE_TEST_CONSTRUCTOR4_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytecode_node_test_constructor4_test_test_info() {
    *BYTECODE_NODE_TEST_CONSTRUCTOR4_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeNodeTestConstructor4Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeNodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Constructor4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                42,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                42,
            ),
            UniquePtrBytecodeNodeTestConstructor4Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeNodeTestConstructor4Test>>(
                    TestFactoryImplVtable::<BytecodeNodeTestConstructor4Test>::new_bytecode_node_test_constructor4_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeNodeTestConstructor4Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_NODE_TEST_CONSTRUCTOR4_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTestConstructor4TestVtable {
    pub destroy: unsafe fn(*mut BytecodeNodeTestConstructor4Test),
    pub delete: unsafe fn(*mut BytecodeNodeTestConstructor4Test),
    pub set_up: unsafe fn(*mut BytecodeNodeTestConstructor4Test),
    pub tear_down: unsafe fn(*mut BytecodeNodeTestConstructor4Test),
    pub test_body: unsafe fn(*mut BytecodeNodeTestConstructor4Test),
    pub setup: unsafe fn(*mut BytecodeNodeTestConstructor4Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_NODE_TEST_CONSTRUCTOR4_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeNodeTestConstructor4TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeNodeTestConstructor4TestVtable {
        destroy: BytecodeNodeTestConstructor4Test::destroy,
        delete: |p0| unsafe {
            BytecodeNodeTestConstructor4Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeNodeTestConstructor4Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTestConstructor5Test {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BytecodeNodeTestConstructor5Test {
    pub unsafe fn test_body(this: *mut Self) {
        let operands: [u32; 4] = [0x71, 0xA5, 0x5A, 0xFC];
        rt::local!(
            node = BytecodeNode::construct_with_operand1_and_operand2_and_operand3(
                Bytecode::ForInNext,
                operands[0],
                operands[1],
                operands[2],
                operands[3],
                &mut BytecodeSourceInfo::new()
            )
        );
        check_eq!(BytecodeNode::operand_count(node), 4, c"node.operand_count() == 4");
        let _cmp = cmp_eq_impl_bytecode(BytecodeNode::bytecode(node), Bytecode::ForInNext);
        rt::check!(_cmp, v8_fatal, c"node.bytecode() == Bytecode::kForInNext");
        check_eq_2!(BytecodeNode::operand(node, 0), operands[0], c"node.operand(0) == operands[0]");
        check_eq_2!(BytecodeNode::operand(node, 1), operands[1], c"node.operand(1) == operands[1]");
        check_eq_2!(BytecodeNode::operand(node, 2), operands[2], c"node.operand(2) == operands[2]");
        check_eq_2!(BytecodeNode::operand(node, 3), operands[3], c"node.operand(3) == operands[3]");
        check!(!BytecodeSourceInfo::is_valid(BytecodeNode::source_info(node)), c"!node.source_info().is_valid()");
    }
}

pub static BYTECODE_NODE_TEST_CONSTRUCTOR5_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytecode_node_test_constructor5_test_test_info() {
    *BYTECODE_NODE_TEST_CONSTRUCTOR5_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeNodeTestConstructor5Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeNodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Constructor5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                54,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                54,
            ),
            UniquePtrBytecodeNodeTestConstructor5Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeNodeTestConstructor5Test>>(
                    TestFactoryImplVtable::<BytecodeNodeTestConstructor5Test>::new_bytecode_node_test_constructor5_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeNodeTestConstructor5Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_NODE_TEST_CONSTRUCTOR5_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTestConstructor5TestVtable {
    pub destroy: unsafe fn(*mut BytecodeNodeTestConstructor5Test),
    pub delete: unsafe fn(*mut BytecodeNodeTestConstructor5Test),
    pub set_up: unsafe fn(*mut BytecodeNodeTestConstructor5Test),
    pub tear_down: unsafe fn(*mut BytecodeNodeTestConstructor5Test),
    pub test_body: unsafe fn(*mut BytecodeNodeTestConstructor5Test),
    pub setup: unsafe fn(*mut BytecodeNodeTestConstructor5Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_NODE_TEST_CONSTRUCTOR5_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeNodeTestConstructor5TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeNodeTestConstructor5TestVtable {
        destroy: BytecodeNodeTestConstructor5Test::destroy,
        delete: |p0| unsafe {
            BytecodeNodeTestConstructor5Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeNodeTestConstructor5Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTestEqualityTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BytecodeNodeTestEqualityTest {
    pub unsafe fn test_body(this: *mut Self) {
        let operands: [u32; 4] = [0x71, 0xA5, 0x5A, 0xFC];
        rt::local!(
            node = BytecodeNode::construct_with_operand1_and_operand2_and_operand3(
                Bytecode::ForInNext,
                operands[0],
                operands[1],
                operands[2],
                operands[3],
                &mut BytecodeSourceInfo::new()
            )
        );
        let _cmp = cmp_eq_impl_8::<BytecodeNode, *const BytecodeNode>(node, node);
        rt::check!(_cmp, v8_fatal, c"node == node");
        rt::local!(
            other = BytecodeNode::construct_with_operand1_and_operand2_and_operand3(
                Bytecode::ForInNext,
                operands[0],
                operands[1],
                operands[2],
                operands[3],
                &mut BytecodeSourceInfo::new()
            )
        );
        let _cmp = cmp_eq_impl_8::<BytecodeNode, *const BytecodeNode>(node, other);
        rt::check!(_cmp, v8_fatal, c"node == other");
    }
}

pub static BYTECODE_NODE_TEST_EQUALITY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytecode_node_test_equality_test_test_info() {
    *BYTECODE_NODE_TEST_EQUALITY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeNodeTestEqualityTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeNodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Equality".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                67,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                67,
            ),
            UniquePtrBytecodeNodeTestEqualityTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeNodeTestEqualityTest>>(
                    TestFactoryImplVtable::<BytecodeNodeTestEqualityTest>::new_bytecode_node_test_equality_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeNodeTestEqualityTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_NODE_TEST_EQUALITY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTestEqualityTestVtable {
    pub destroy: unsafe fn(*mut BytecodeNodeTestEqualityTest),
    pub delete: unsafe fn(*mut BytecodeNodeTestEqualityTest),
    pub set_up: unsafe fn(*mut BytecodeNodeTestEqualityTest),
    pub tear_down: unsafe fn(*mut BytecodeNodeTestEqualityTest),
    pub test_body: unsafe fn(*mut BytecodeNodeTestEqualityTest),
    pub setup: unsafe fn(*mut BytecodeNodeTestEqualityTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_NODE_TEST_EQUALITY_TEST_VTABLE: rt::Const<(rt::VTable<BytecodeNodeTestEqualityTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeNodeTestEqualityTestVtable {
            destroy: BytecodeNodeTestEqualityTest::destroy,
            delete: |p0| unsafe {
                BytecodeNodeTestEqualityTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BytecodeNodeTestEqualityTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTestEqualityWithSourceInfoTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BytecodeNodeTestEqualityWithSourceInfoTest {
    pub unsafe fn test_body(this: *mut Self) {
        let operands: [u32; 4] = [0x71, 0xA5, 0x5A, 0xFC];
        let first_source_info = BytecodeSourceInfo::with_source_position(3, true, true);
        rt::local!(
            node = BytecodeNode::construct_with_operand1_and_operand2_and_operand3(
                Bytecode::ForInNext,
                operands[0],
                operands[1],
                operands[2],
                operands[3],
                &mut { first_source_info }
            )
        );
        let _cmp = cmp_eq_impl_8::<BytecodeNode, *const BytecodeNode>(node, node);
        rt::check!(_cmp, v8_fatal, c"node == node");
        let second_source_info = BytecodeSourceInfo::with_source_position(3, true, true);
        rt::local!(
            other = BytecodeNode::construct_with_operand1_and_operand2_and_operand3(
                Bytecode::ForInNext,
                operands[0],
                operands[1],
                operands[2],
                operands[3],
                &mut { second_source_info }
            )
        );
        let _cmp = cmp_eq_impl_8::<BytecodeNode, *const BytecodeNode>(node, other);
        rt::check!(_cmp, v8_fatal, c"node == other");
    }
}

pub static BYTECODE_NODE_TEST_EQUALITY_WITH_SOURCE_INFO_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytecode_node_test_equality_with_source_info_test_test_info() {
    *BYTECODE_NODE_TEST_EQUALITY_WITH_SOURCE_INFO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeNodeTestEqualityWithSourceInfoTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeNodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EqualityWithSourceInfo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                77,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                77,
            ),
            UniquePtrBytecodeNodeTestEqualityWithSourceInfoTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeNodeTestEqualityWithSourceInfoTest>>(TestFactoryImplVtable::<BytecodeNodeTestEqualityWithSourceInfoTest>::new_bytecode_node_test_equality_with_source_info_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeNodeTestEqualityWithSourceInfoTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_NODE_TEST_EQUALITY_WITH_SOURCE_INFO_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTestEqualityWithSourceInfoTestVtable {
    pub destroy: unsafe fn(*mut BytecodeNodeTestEqualityWithSourceInfoTest),
    pub delete: unsafe fn(*mut BytecodeNodeTestEqualityWithSourceInfoTest),
    pub set_up: unsafe fn(*mut BytecodeNodeTestEqualityWithSourceInfoTest),
    pub tear_down: unsafe fn(*mut BytecodeNodeTestEqualityWithSourceInfoTest),
    pub test_body: unsafe fn(*mut BytecodeNodeTestEqualityWithSourceInfoTest),
    pub setup: unsafe fn(*mut BytecodeNodeTestEqualityWithSourceInfoTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_NODE_TEST_EQUALITY_WITH_SOURCE_INFO_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeNodeTestEqualityWithSourceInfoTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeNodeTestEqualityWithSourceInfoTestVtable {
        destroy: BytecodeNodeTestEqualityWithSourceInfoTest::destroy,
        delete: |p0| unsafe {
            BytecodeNodeTestEqualityWithSourceInfoTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeNodeTestEqualityWithSourceInfoTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTestNoEqualityWithDifferentSourceInfoTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BytecodeNodeTestNoEqualityWithDifferentSourceInfoTest {
    pub unsafe fn test_body(this: *mut Self) {
        let operands: [u32; 4] = [0x71, 0xA5, 0x5A, 0xFC];
        let source_info = BytecodeSourceInfo::with_source_position(77, true, true);
        rt::local!(
            node = BytecodeNode::construct_with_operand1_and_operand2_and_operand3(
                Bytecode::ForInNext,
                operands[0],
                operands[1],
                operands[2],
                operands[3],
                &mut { source_info }
            )
        );
        rt::local!(
            other = BytecodeNode::construct_with_operand1_and_operand2_and_operand3(
                Bytecode::ForInNext,
                operands[0],
                operands[1],
                operands[2],
                operands[3],
                &mut BytecodeSourceInfo::new()
            )
        );
        let _cmp = cmp_ne_impl::<BytecodeNode>(node, other);
        rt::check!(_cmp, v8_fatal, c"node != other");
    }
}

pub static BYTECODE_NODE_TEST_NO_EQUALITY_WITH_DIFFERENT_SOURCE_INFO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_node_test_no_equality_with_different_source_info_test_test_info() {
    *BYTECODE_NODE_TEST_NO_EQUALITY_WITH_DIFFERENT_SOURCE_INFO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeNodeTestNoEqualityWithDifferentSourceInfoTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeNodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NoEqualityWithDifferentSourceInfo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".as_ptr(),
                89,
            ),
            UniquePtrBytecodeNodeTestNoEqualityWithDifferentSourceInfoTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeNodeTestNoEqualityWithDifferentSourceInfoTest>>(TestFactoryImplVtable::<BytecodeNodeTestNoEqualityWithDifferentSourceInfoTest>::new_bytecode_node_test_no_equality_with_different_source_info_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeNodeTestNoEqualityWithDifferentSourceInfoTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_NODE_TEST_NO_EQUALITY_WITH_DIFFERENT_SOURCE_INFO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTestNoEqualityWithDifferentSourceInfoTestVtable {
    pub destroy: unsafe fn(*mut BytecodeNodeTestNoEqualityWithDifferentSourceInfoTest),
    pub delete: unsafe fn(*mut BytecodeNodeTestNoEqualityWithDifferentSourceInfoTest),
    pub set_up: unsafe fn(*mut BytecodeNodeTestNoEqualityWithDifferentSourceInfoTest),
    pub tear_down: unsafe fn(*mut BytecodeNodeTestNoEqualityWithDifferentSourceInfoTest),
    pub test_body: unsafe fn(*mut BytecodeNodeTestNoEqualityWithDifferentSourceInfoTest),
    pub setup:
        unsafe fn(*mut BytecodeNodeTestNoEqualityWithDifferentSourceInfoTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_NODE_TEST_NO_EQUALITY_WITH_DIFFERENT_SOURCE_INFO_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeNodeTestNoEqualityWithDifferentSourceInfoTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeNodeTestNoEqualityWithDifferentSourceInfoTestVtable {
        destroy: BytecodeNodeTestNoEqualityWithDifferentSourceInfoTest::destroy,
        delete: |p0| unsafe {
            BytecodeNodeTestNoEqualityWithDifferentSourceInfoTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeNodeTestNoEqualityWithDifferentSourceInfoTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
