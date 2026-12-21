// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-node-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrBytecodeNodeTestConstructor1Test, UniquePtrBytecodeNodeTestConstructor2Test,
    UniquePtrBytecodeNodeTestConstructor3Test, UniquePtrBytecodeNodeTestConstructor4Test,
    UniquePtrBytecodeNodeTestConstructor5Test, UniquePtrBytecodeNodeTestEqualityTest,
    UniquePtrBytecodeNodeTestEqualityWithSourceInfoTest,
    UniquePtrBytecodeNodeTestNoEqualityWithDifferentSourceInfoTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::{check, check_eq, v8_fatal};
use crate::src::interpreter::bytecode_node::BytecodeNode;
use crate::src::interpreter::bytecode_source_info::BytecodeSourceInfo;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::test_::unittests::copies::src::base::logging::{cmp_eq_impl_bytecode_node, cmp_ne_impl_bytecode_node};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_and_zone;
use crate::test_::unittests::test_utils::TestWithIsolateAndZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeTestConstructor1Test {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(BytecodeNodeTestConstructor1Test, base: TestWithIsolateAndZone);

impl BytecodeNodeTestConstructor1Test {
    pub unsafe fn test_body(&self) {
        let node = BytecodeNode::new(Bytecode::LdaZero, Ptr::to(&mut BytecodeSourceInfo::new()));
        let _cmp = matches!(node.bytecode(), Bytecode::LdaZero);
        rt::check!(_cmp, v8_fatal, c"node.bytecode() == Bytecode::kLdaZero");
        check_eq!(node.operand_count(), 0, c"node.operand_count() == 0");
        check!(!node.source_info().is_valid(), c"!node.source_info().is_valid()");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeNodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Constructor1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/interpreter/bytecode-node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    16,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".p(),
                16,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".p(),
                16,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBytecodeNodeTestConstructor1Test>(
                    TestFactoryImpl::<BytecodeNodeTestConstructor1Test>::new_bytecode_node_test_constructor1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BytecodeNodeTestConstructor1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BYTECODE_NODE_TEST_CONSTRUCTOR1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeNodeTestConstructor1TestVtable {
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
pub struct BytecodeNodeTestConstructor2Test {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(BytecodeNodeTestConstructor2Test, base: TestWithIsolateAndZone);

impl BytecodeNodeTestConstructor2Test {
    pub unsafe fn test_body(&self) {
        let operands: [u32; 1] = [0x11];
        rt::local!(
            node = BytecodeNode::construct(Bytecode::JumpIfTrue, operands[0], Ptr::to(&mut BytecodeSourceInfo::new()))
        );
        let _cmp = matches!(node.bytecode(), Bytecode::JumpIfTrue);
        rt::check!(_cmp, v8_fatal, c"node.bytecode() == Bytecode::kJumpIfTrue");
        check_eq!(node.operand_count(), 1, c"node.operand_count() == 1");
        check_eq!(node.operand(0), operands[0], c"node.operand(0) == operands[0]");
        check!(!node.source_info().is_valid(), c"!node.source_info().is_valid()");
    }
}

pub static BYTECODE_NODE_TEST_CONSTRUCTOR2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytecode_node_test_constructor2_test_test_info() {
    *BYTECODE_NODE_TEST_CONSTRUCTOR2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeNodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Constructor2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/interpreter/bytecode-node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    23,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".p(),
                23,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".p(),
                23,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBytecodeNodeTestConstructor2Test>(
                    TestFactoryImpl::<BytecodeNodeTestConstructor2Test>::new_bytecode_node_test_constructor2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BytecodeNodeTestConstructor2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BYTECODE_NODE_TEST_CONSTRUCTOR2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeNodeTestConstructor2TestVtable {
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
pub struct BytecodeNodeTestConstructor3Test {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(BytecodeNodeTestConstructor3Test, base: TestWithIsolateAndZone);

impl BytecodeNodeTestConstructor3Test {
    pub unsafe fn test_body(&self) {
        let operands: [u32; 2] = [0x11, 0x22];
        rt::local!(
            node = BytecodeNode::construct_with_operand1(
                Bytecode::LdaGlobal,
                operands[0],
                operands[1],
                Ptr::to(&mut BytecodeSourceInfo::new())
            )
        );
        let _cmp = matches!(node.bytecode(), Bytecode::LdaGlobal);
        rt::check!(_cmp, v8_fatal, c"node.bytecode() == Bytecode::kLdaGlobal");
        check_eq!(node.operand_count(), 2, c"node.operand_count() == 2");
        check_eq!(node.operand(0), operands[0], c"node.operand(0) == operands[0]");
        check_eq!(node.operand(1), operands[1], c"node.operand(1) == operands[1]");
        check!(!node.source_info().is_valid(), c"!node.source_info().is_valid()");
    }
}

pub static BYTECODE_NODE_TEST_CONSTRUCTOR3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytecode_node_test_constructor3_test_test_info() {
    *BYTECODE_NODE_TEST_CONSTRUCTOR3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeNodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Constructor3".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/interpreter/bytecode-node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    32,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".p(),
                32,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".p(),
                32,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBytecodeNodeTestConstructor3Test>(
                    TestFactoryImpl::<BytecodeNodeTestConstructor3Test>::new_bytecode_node_test_constructor3_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BytecodeNodeTestConstructor3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BYTECODE_NODE_TEST_CONSTRUCTOR3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeNodeTestConstructor3TestVtable {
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
pub struct BytecodeNodeTestConstructor4Test {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(BytecodeNodeTestConstructor4Test, base: TestWithIsolateAndZone);

impl BytecodeNodeTestConstructor4Test {
    pub unsafe fn test_body(&self) {
        let operands: [u32; 3] = [0x11, 0x22, 0x33];
        rt::local!(
            node = BytecodeNode::construct_with_operand1_and_operand2(
                Bytecode::GetNamedProperty,
                operands[0],
                operands[1],
                operands[2],
                Ptr::to(&mut BytecodeSourceInfo::new())
            )
        );
        check_eq!(node.operand_count(), 3, c"node.operand_count() == 3");
        let _cmp = matches!(node.bytecode(), Bytecode::GetNamedProperty);
        rt::check!(_cmp, v8_fatal, c"node.bytecode() == Bytecode::kGetNamedProperty");
        check_eq!(node.operand(0), operands[0], c"node.operand(0) == operands[0]");
        check_eq!(node.operand(1), operands[1], c"node.operand(1) == operands[1]");
        check_eq!(node.operand(2), operands[2], c"node.operand(2) == operands[2]");
        check!(!node.source_info().is_valid(), c"!node.source_info().is_valid()");
    }
}

pub static BYTECODE_NODE_TEST_CONSTRUCTOR4_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytecode_node_test_constructor4_test_test_info() {
    *BYTECODE_NODE_TEST_CONSTRUCTOR4_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeNodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Constructor4".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/interpreter/bytecode-node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    42,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".p(),
                42,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".p(),
                42,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBytecodeNodeTestConstructor4Test>(
                    TestFactoryImpl::<BytecodeNodeTestConstructor4Test>::new_bytecode_node_test_constructor4_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BytecodeNodeTestConstructor4Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BYTECODE_NODE_TEST_CONSTRUCTOR4_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeNodeTestConstructor4TestVtable {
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
pub struct BytecodeNodeTestConstructor5Test {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(BytecodeNodeTestConstructor5Test, base: TestWithIsolateAndZone);

impl BytecodeNodeTestConstructor5Test {
    pub unsafe fn test_body(&self) {
        let operands: [u32; 4] = [0x71, 0xA5, 0x5A, 0xFC];
        rt::local!(
            node = BytecodeNode::construct_with_operand1_and_operand2_and_operand3(
                Bytecode::ForInNext,
                operands[0],
                operands[1],
                operands[2],
                operands[3],
                Ptr::to(&mut BytecodeSourceInfo::new())
            )
        );
        check_eq!(node.operand_count(), 4, c"node.operand_count() == 4");
        let _cmp = matches!(node.bytecode(), Bytecode::ForInNext);
        rt::check!(_cmp, v8_fatal, c"node.bytecode() == Bytecode::kForInNext");
        check_eq!(node.operand(0), operands[0], c"node.operand(0) == operands[0]");
        check_eq!(node.operand(1), operands[1], c"node.operand(1) == operands[1]");
        check_eq!(node.operand(2), operands[2], c"node.operand(2) == operands[2]");
        check_eq!(node.operand(3), operands[3], c"node.operand(3) == operands[3]");
        check!(!node.source_info().is_valid(), c"!node.source_info().is_valid()");
    }
}

pub static BYTECODE_NODE_TEST_CONSTRUCTOR5_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytecode_node_test_constructor5_test_test_info() {
    *BYTECODE_NODE_TEST_CONSTRUCTOR5_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeNodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Constructor5".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/interpreter/bytecode-node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    54,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".p(),
                54,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".p(),
                54,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBytecodeNodeTestConstructor5Test>(
                    TestFactoryImpl::<BytecodeNodeTestConstructor5Test>::new_bytecode_node_test_constructor5_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BytecodeNodeTestConstructor5Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BYTECODE_NODE_TEST_CONSTRUCTOR5_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeNodeTestConstructor5TestVtable {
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
pub struct BytecodeNodeTestEqualityTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(BytecodeNodeTestEqualityTest, base: TestWithIsolateAndZone);

impl BytecodeNodeTestEqualityTest {
    pub unsafe fn test_body(&self) {
        let operands: [u32; 4] = [0x71, 0xA5, 0x5A, 0xFC];
        rt::local!(
            node = BytecodeNode::construct_with_operand1_and_operand2_and_operand3(
                Bytecode::ForInNext,
                operands[0],
                operands[1],
                operands[2],
                operands[3],
                Ptr::to(&mut BytecodeSourceInfo::new())
            )
        );
        let _cmp = cmp_eq_impl_bytecode_node(node, node);
        rt::check!(_cmp, v8_fatal, c"node == node");
        rt::local!(
            other = BytecodeNode::construct_with_operand1_and_operand2_and_operand3(
                Bytecode::ForInNext,
                operands[0],
                operands[1],
                operands[2],
                operands[3],
                Ptr::to(&mut BytecodeSourceInfo::new())
            )
        );
        let _cmp = cmp_eq_impl_bytecode_node(node, other);
        rt::check!(_cmp, v8_fatal, c"node == other");
    }
}

pub static BYTECODE_NODE_TEST_EQUALITY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytecode_node_test_equality_test_test_info() {
    *BYTECODE_NODE_TEST_EQUALITY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeNodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Equality".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/interpreter/bytecode-node-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    67,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".p(),
                67,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-node-unittest.cc".p(),
                67,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBytecodeNodeTestEqualityTest>(
                    TestFactoryImpl::<BytecodeNodeTestEqualityTest>::new_bytecode_node_test_equality_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BytecodeNodeTestEqualityTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BYTECODE_NODE_TEST_EQUALITY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: BytecodeNodeTestEqualityTestVtable {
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
pub struct BytecodeNodeTestEqualityWithSourceInfoTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(BytecodeNodeTestEqualityWithSourceInfoTest, base: TestWithIsolateAndZone);

impl BytecodeNodeTestEqualityWithSourceInfoTest {
    pub unsafe fn test_body(&self) {
        let operands: [u32; 4] = [0x71, 0xA5, 0x5A, 0xFC];
        let first_source_info = BytecodeSourceInfo::with_source_position(3, true, true);
        rt::local!(
            node = BytecodeNode::construct_with_operand1_and_operand2_and_operand3(
                Bytecode::ForInNext,
                operands[0],
                operands[1],
                operands[2],
                operands[3],
                Ptr::to(&mut { first_source_info })
            )
        );
        let _cmp = cmp_eq_impl_bytecode_node(node, node);
        rt::check!(_cmp, v8_fatal, c"node == node");
        let second_source_info = BytecodeSourceInfo::with_source_position(3, true, true);
        rt::local!(
            other = BytecodeNode::construct_with_operand1_and_operand2_and_operand3(
                Bytecode::ForInNext,
                operands[0],
                operands[1],
                operands[2],
                operands[3],
                Ptr::to(&mut { second_source_info })
            )
        );
        let _cmp = cmp_eq_impl_bytecode_node(node, other);
        rt::check!(_cmp, v8_fatal, c"node == other");
    }
}

pub static BYTECODE_NODE_TEST_EQUALITY_WITH_SOURCE_INFO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytecode_node_test_equality_with_source_info_test_test_info() {
    *BYTECODE_NODE_TEST_EQUALITY_WITH_SOURCE_INFO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeNodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"EqualityWithSourceInfo".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-node-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 77)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-node-unittest.cc".p(), 77), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-node-unittest.cc".p(), 77), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeNodeTestEqualityWithSourceInfoTest>(TestFactoryImpl::<BytecodeNodeTestEqualityWithSourceInfoTest>::new_bytecode_node_test_equality_with_source_info_test())).0).release().cast())
    };
}

impl BytecodeNodeTestEqualityWithSourceInfoTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_NODE_TEST_EQUALITY_WITH_SOURCE_INFO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeNodeTestEqualityWithSourceInfoTestVtable {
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
pub struct BytecodeNodeTestNoEqualityWithDifferentSourceInfoTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(BytecodeNodeTestNoEqualityWithDifferentSourceInfoTest, base: TestWithIsolateAndZone);

impl BytecodeNodeTestNoEqualityWithDifferentSourceInfoTest {
    pub unsafe fn test_body(&self) {
        let operands: [u32; 4] = [0x71, 0xA5, 0x5A, 0xFC];
        let source_info = BytecodeSourceInfo::with_source_position(77, true, true);
        rt::local!(
            node = BytecodeNode::construct_with_operand1_and_operand2_and_operand3(
                Bytecode::ForInNext,
                operands[0],
                operands[1],
                operands[2],
                operands[3],
                Ptr::to(&mut { source_info })
            )
        );
        rt::local!(
            other = BytecodeNode::construct_with_operand1_and_operand2_and_operand3(
                Bytecode::ForInNext,
                operands[0],
                operands[1],
                operands[2],
                operands[3],
                Ptr::to(&mut BytecodeSourceInfo::new())
            )
        );
        let _cmp = cmp_ne_impl_bytecode_node(node, other);
        rt::check!(_cmp, v8_fatal, c"node != other");
    }
}

pub static BYTECODE_NODE_TEST_NO_EQUALITY_WITH_DIFFERENT_SOURCE_INFO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_node_test_no_equality_with_different_source_info_test_test_info() {
    *BYTECODE_NODE_TEST_NO_EQUALITY_WITH_DIFFERENT_SOURCE_INFO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeNodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"NoEqualityWithDifferentSourceInfo".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-node-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 89)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-node-unittest.cc".p(), 89), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-node-unittest.cc".p(), 89), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeNodeTestNoEqualityWithDifferentSourceInfoTest>(TestFactoryImpl::<BytecodeNodeTestNoEqualityWithDifferentSourceInfoTest>::new_bytecode_node_test_no_equality_with_different_source_info_test())).0).release().cast())
    };
}

impl BytecodeNodeTestNoEqualityWithDifferentSourceInfoTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_NODE_TEST_NO_EQUALITY_WITH_DIFFERENT_SOURCE_INFO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeNodeTestNoEqualityWithDifferentSourceInfoTestVtable {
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
