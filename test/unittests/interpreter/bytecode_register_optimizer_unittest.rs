// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-register-optimizer-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrBytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest,
    UniquePtrBytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest,
    UniquePtrBytecodeRegisterOptimizerTestReleasedRegisterUsedTest,
    UniquePtrBytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest,
    UniquePtrBytecodeRegisterOptimizerTestStoresToLocalsImmediateTest,
    UniquePtrBytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest,
    UniquePtrBytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest,
    UniquePtrBytecodeRegisterOptimizerTestTemporaryNotEmittedTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::logging::{check_eq, v8_fatal};
use crate::src::interpreter::bytecode_operands::implicit_register_use;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecode_register_allocator::BytecodeRegisterAllocator;
use crate::src::interpreter::bytecode_register_optimizer::{
    BytecodeRegisterOptimizer, BytecodeRegisterOptimizerBytecodeWriter,
};
use crate::src::interpreter::bytecodes::Bytecode;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_bytecode_register_optimizer_test;
use crate::test_::unittests::interpreter::bytecode_utils::BytecodeUtils;
use crate::test_::unittests::test_utils::{TestWithIsolateAndZone, TestWithIsolateAndZoneVtable};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestInfo};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTest {
    pub base_bytecode_writer: BytecodeRegisterOptimizerBytecodeWriter,
    pub base_with_zone_mixin: TestWithIsolateAndZone,
    pub register_allocator: Ptr<BytecodeRegisterAllocator>,
    pub register_optimizer: Ptr<BytecodeRegisterOptimizer>,
    pub output: vector<RegisterTransfer, allocator<RegisterTransfer>>,
}

rt::derives!(BytecodeRegisterOptimizerTest, base_bytecode_writer: BytecodeRegisterOptimizerBytecodeWriter);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterTransfer {
    pub bytecode: Bytecode,
    pub input: Register,
    pub output: Register,
}

impl BytecodeRegisterOptimizerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<BytecodeRegisterOptimizerBytecodeWriter>().m() =
            BytecodeRegisterOptimizerBytecodeWriter::new();
        rt::base_after!(self.p(), BytecodeRegisterOptimizerBytecodeWriter, TestWithIsolateAndZone).construct();
        self.m().vptr = Ptr::new(rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_VTABLE));
        self.m().base_with_zone_mixin.vptr = Ptr::new(rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_VTABLE, 1));
        self.m().output = vector::<RegisterTransfer, allocator<RegisterTransfer>>::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_VTABLE));
        self.m().base_with_zone_mixin.vptr = Ptr::new(rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_VTABLE, 1));
        if !self.register_allocator.is_null() {
            rt::operator_delete(self.register_allocator.cast::<rt::c_void>());
        }
        self.output.destroy();
        rt::base_after!(self.p(), BytecodeRegisterOptimizerBytecodeWriter, TestWithIsolateAndZone).destroy();
        BytecodeRegisterOptimizerBytecodeWriter::destroy(self);
    }

    #[inline]
    pub unsafe fn initialize(&self, number_of_parameters: i32, number_of_locals: i32) {
        self.m().register_allocator = rt::new_at(
            rt::operator_new(size_of::<BytecodeRegisterAllocator>()).cast::<BytecodeRegisterAllocator>(),
            BytecodeRegisterAllocator::new(number_of_locals),
        );
        self.m().register_optimizer =
            rt::base_after!(self.p(), BytecodeRegisterOptimizerBytecodeWriter, TestWithIsolateAndZone)
                .zone()
                .make_bytecode_register_optimizer(
                    rt::base_after!(self.p(), BytecodeRegisterOptimizerBytecodeWriter, TestWithIsolateAndZone).zone(),
                    self.register_allocator,
                    number_of_locals,
                    number_of_parameters,
                    self.p().cast(),
                );
    }

    #[inline]
    pub unsafe fn emit_ldar(&self, input: Register) {
        self.output.push_back_move(RegisterTransfer {
            bytecode: Bytecode::Ldar,
            input,
            output: Register::new(Register::INVALID_INDEX),
        });
    }

    #[inline]
    pub unsafe fn emit_star(&self, output: Register) {
        self.output.push_back_move(RegisterTransfer {
            bytecode: Bytecode::Star,
            input: Register::new(Register::INVALID_INDEX),
            output,
        });
    }

    #[inline]
    pub unsafe fn emit_mov(&self, input: Register, output: Register) {
        self.output.push_back_move(RegisterTransfer { bytecode: Bytecode::Mov, input, output });
    }

    #[inline]
    pub unsafe fn allocator(&self) -> Ptr<BytecodeRegisterAllocator> { self.register_allocator }

    #[inline]
    pub unsafe fn optimizer(&self) -> Ptr<BytecodeRegisterOptimizer> { self.register_optimizer }

    #[inline]
    pub unsafe fn new_temporary(&self) -> Register { self.allocator().new_register() }

    #[inline]
    pub unsafe fn release_temporaries(&self, reg: Register) { self.allocator().release_registers(reg.index()); }

    #[inline]
    pub unsafe fn write_count(&self) -> usize { self.output.size() }

    #[inline]
    pub unsafe fn output(&self) -> Ptr<vector<RegisterTransfer, allocator<RegisterTransfer>>> { self.output.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTestVtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterOptimizerTest),
    pub delete: unsafe fn(*mut BytecodeRegisterOptimizerTest),
    pub emit_ldar: unsafe fn(*mut BytecodeRegisterOptimizerTest, u32),
    pub emit_star: unsafe fn(*mut BytecodeRegisterOptimizerTest, u32),
    pub emit_mov: unsafe fn(*mut BytecodeRegisterOptimizerTest, u32, u32),
}

pub static BYTECODE_REGISTER_OPTIMIZER_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeRegisterOptimizerTestVtable>,
    rt::VTable<TestWithIsolateAndZoneVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BytecodeRegisterOptimizerTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            emit_ldar: |p0, p1| unsafe { (*p0).emit_ldar(rt::same_bytes(p1)) },
            emit_star: |p0, p1| unsafe { (*p0).emit_star(rt::same_bytes(p1)) },
            emit_mov: |p0, p1, p2| unsafe { (*p0).emit_mov(rt::same_bytes(p1), rt::same_bytes(p2)) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(BytecodeRegisterOptimizerTest, base_with_zone_mixin) as isize),
        type_info: ptr::null(),
        slots: TestWithIsolateAndZoneVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(BytecodeRegisterOptimizerTest, base_with_zone_mixin))
                    .cast::<BytecodeRegisterOptimizerTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(BytecodeRegisterOptimizerTest, base_with_zone_mixin))
                    .cast::<BytecodeRegisterOptimizerTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(BytecodeRegisterOptimizerTest, base_with_zone_mixin))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
));

// Sanity tests.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest {
    pub base: BytecodeRegisterOptimizerTest,
}

rt::derives!(BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest, base: BytecodeRegisterOptimizerTest);

impl BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest {
    pub unsafe fn test_body(&self) {
        self.initialize(1, 1);
        let temp = self.new_temporary();
        self.optimizer().do_star(temp);
        check_eq!(self.write_count(), 0, c"write_count() == 0u");
        self.optimizer().flush();
        check_eq!(self.write_count(), 1, c"write_count() == 1u");
        let _cmp = matches!(self.output().at(0).bytecode, Bytecode::Star);
        rt::check!(_cmp, v8_fatal, c"output()->at(0).bytecode == Bytecode::kStar");
        check_eq!(self.output().at(0).output.index(), temp.index(), c"output()->at(0).output.index() == temp.index()");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeRegisterOptimizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TemporaryMaterializedForFlush".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 68)).0), get_type_id_bytecode_register_optimizer_test(), SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".p(), 68), SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".p(), 68), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest>(TestFactoryImpl::<BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest>::new_bytecode_register_optimizer_test_temporary_materialized_for_flush_test())).0).release().cast())
    };
}

impl BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeRegisterOptimizerTest::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_TEMPORARY_MATERIALIZED_FOR_FLUSH_TEST_VTABLE));
        self.m().base_with_zone_mixin.vptr =
            Ptr::new(rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_TEMPORARY_MATERIALIZED_FOR_FLUSH_TEST_VTABLE, 1));
        // Sanity tests.
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeRegisterOptimizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTestVtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest),
    pub delete: unsafe fn(*mut BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest),
    pub emit_ldar: unsafe fn(*mut BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest, u32),
    pub emit_star: unsafe fn(*mut BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest, u32),
    pub emit_mov: unsafe fn(*mut BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest, u32, u32),
    pub test_body: unsafe fn(*mut BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest),
}

pub static BYTECODE_REGISTER_OPTIMIZER_TEST_TEMPORARY_MATERIALIZED_FOR_FLUSH_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTestVtable>,
    rt::VTable<TestWithIsolateAndZoneVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            emit_ldar: |p0, p1| unsafe {
                Ptr::new(p0 as *mut BytecodeRegisterOptimizerTest).emit_ldar(rt::same_bytes(p1))
            },
            emit_star: |p0, p1| unsafe {
                Ptr::new(p0 as *mut BytecodeRegisterOptimizerTest).emit_star(rt::same_bytes(p1))
            },
            emit_mov: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut BytecodeRegisterOptimizerTest).emit_mov(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            test_body: |p0| unsafe { (*p0).test_body() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest,
            base.base_with_zone_mixin
        ) as isize),
        type_info: ptr::null(),
        slots: TestWithIsolateAndZoneVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest,
                        base.base_with_zone_mixin
                    ))
                    .cast::<BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest,
                        base.base_with_zone_mixin
                    ))
                    .cast::<BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest,
                            base.base_with_zone_mixin
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest,
                        base.base_with_zone_mixin
                    ))
                    .cast::<BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest>()
                    .test_body()
            },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest {
    pub base: BytecodeRegisterOptimizerTest,
}

rt::derives!(BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest, base: BytecodeRegisterOptimizerTest);

impl BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest {
    pub unsafe fn test_body(&self) {
        self.initialize(1, 1);
        let temp = self.new_temporary();
        self.optimizer().do_star(temp);
        check_eq!(self.write_count(), 0, c"write_count() == 0u");
        self.optimizer().prepare_for_bytecode::<{ Bytecode::Jump as u8 }, { implicit_register_use::NONE }>();
        check_eq!(self.write_count(), 1, c"write_count() == 1u");
        let _cmp = matches!(self.output().at(0).bytecode, Bytecode::Star);
        rt::check!(_cmp, v8_fatal, c"output()->at(0).bytecode == Bytecode::kStar");
        check_eq!(self.output().at(0).output.index(), temp.index(), c"output()->at(0).output.index() == temp.index()");
    }
}

pub static BYTECODE_REGISTER_OPTIMIZER_TEST_TEMPORARY_MATERIALIZED_FOR_JUMP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_register_optimizer_test_temporary_materialized_for_jump_test_test_info() {
    *BYTECODE_REGISTER_OPTIMIZER_TEST_TEMPORARY_MATERIALIZED_FOR_JUMP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeRegisterOptimizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TemporaryMaterializedForJump".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 79)).0), get_type_id_bytecode_register_optimizer_test(), SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".p(), 79), SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".p(), 79), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest>(TestFactoryImpl::<BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest>::new_bytecode_register_optimizer_test_temporary_materialized_for_jump_test())).0).release().cast())
    };
}

impl BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeRegisterOptimizerTest::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_TEMPORARY_MATERIALIZED_FOR_JUMP_TEST_VTABLE));
        self.m().base_with_zone_mixin.vptr =
            Ptr::new(rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_TEMPORARY_MATERIALIZED_FOR_JUMP_TEST_VTABLE, 1));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeRegisterOptimizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTestVtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest),
    pub delete: unsafe fn(*mut BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest),
    pub emit_ldar: unsafe fn(*mut BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest, u32),
    pub emit_star: unsafe fn(*mut BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest, u32),
    pub emit_mov: unsafe fn(*mut BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest, u32, u32),
    pub test_body: unsafe fn(*mut BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest),
}

pub static BYTECODE_REGISTER_OPTIMIZER_TEST_TEMPORARY_MATERIALIZED_FOR_JUMP_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTestVtable>,
    rt::VTable<TestWithIsolateAndZoneVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            emit_ldar: |p0, p1| unsafe {
                Ptr::new(p0 as *mut BytecodeRegisterOptimizerTest).emit_ldar(rt::same_bytes(p1))
            },
            emit_star: |p0, p1| unsafe {
                Ptr::new(p0 as *mut BytecodeRegisterOptimizerTest).emit_star(rt::same_bytes(p1))
            },
            emit_mov: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut BytecodeRegisterOptimizerTest).emit_mov(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            test_body: |p0| unsafe { (*p0).test_body() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest,
            base.base_with_zone_mixin
        ) as isize),
        type_info: ptr::null(),
        slots: TestWithIsolateAndZoneVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest,
                        base.base_with_zone_mixin
                    ))
                    .cast::<BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest,
                        base.base_with_zone_mixin
                    ))
                    .cast::<BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest,
                            base.base_with_zone_mixin
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest,
                        base.base_with_zone_mixin
                    ))
                    .cast::<BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest>()
                    .test_body()
            },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
));

// Basic Register Optimizations

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTestTemporaryNotEmittedTest {
    pub base: BytecodeRegisterOptimizerTest,
}

rt::derives!(BytecodeRegisterOptimizerTestTemporaryNotEmittedTest, base: BytecodeRegisterOptimizerTest);

impl BytecodeRegisterOptimizerTestTemporaryNotEmittedTest {
    pub unsafe fn test_body(&self) {
        self.initialize(3, 1);
        let parameter = Register::from_parameter_index(1);
        self.optimizer().do_ldar(parameter);
        check_eq!(self.write_count(), 0, c"write_count() == 0u");
        let temp = self.new_temporary();
        self.optimizer().do_star(temp);
        self.release_temporaries(temp);
        check_eq!(self.write_count(), 0, c"write_count() == 0u");
        self.optimizer()
            .prepare_for_bytecode::<{ Bytecode::Return as u8 }, { implicit_register_use::READ_ACCUMULATOR }>();
        let _cmp = matches!(self.output().at(0).bytecode, Bytecode::Ldar);
        rt::check!(_cmp, v8_fatal, c"output()->at(0).bytecode == Bytecode::kLdar");
        check_eq!(
            self.output().at(0).input.index(),
            parameter.index(),
            c"output()->at(0).input.index() == parameter.index()"
        );
    }
}

pub static BYTECODE_REGISTER_OPTIMIZER_TEST_TEMPORARY_NOT_EMITTED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_register_optimizer_test_temporary_not_emitted_test_test_info() {
    *BYTECODE_REGISTER_OPTIMIZER_TEST_TEMPORARY_NOT_EMITTED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeRegisterOptimizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TemporaryNotEmitted".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 93)).0), get_type_id_bytecode_register_optimizer_test(), SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".p(), 93), SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".p(), 93), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeRegisterOptimizerTestTemporaryNotEmittedTest>(TestFactoryImpl::<BytecodeRegisterOptimizerTestTemporaryNotEmittedTest>::new_bytecode_register_optimizer_test_temporary_not_emitted_test())).0).release().cast())
    };
}

impl BytecodeRegisterOptimizerTestTemporaryNotEmittedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeRegisterOptimizerTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_TEMPORARY_NOT_EMITTED_TEST_VTABLE));
        self.m().base_with_zone_mixin.vptr =
            Ptr::new(rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_TEMPORARY_NOT_EMITTED_TEST_VTABLE, 1));
        // Basic Register Optimizations
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeRegisterOptimizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTestTemporaryNotEmittedTestVtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterOptimizerTestTemporaryNotEmittedTest),
    pub delete: unsafe fn(*mut BytecodeRegisterOptimizerTestTemporaryNotEmittedTest),
    pub emit_ldar: unsafe fn(*mut BytecodeRegisterOptimizerTestTemporaryNotEmittedTest, u32),
    pub emit_star: unsafe fn(*mut BytecodeRegisterOptimizerTestTemporaryNotEmittedTest, u32),
    pub emit_mov: unsafe fn(*mut BytecodeRegisterOptimizerTestTemporaryNotEmittedTest, u32, u32),
    pub test_body: unsafe fn(*mut BytecodeRegisterOptimizerTestTemporaryNotEmittedTest),
}

pub static BYTECODE_REGISTER_OPTIMIZER_TEST_TEMPORARY_NOT_EMITTED_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeRegisterOptimizerTestTemporaryNotEmittedTestVtable>,
    rt::VTable<TestWithIsolateAndZoneVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BytecodeRegisterOptimizerTestTemporaryNotEmittedTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            emit_ldar: |p0, p1| unsafe {
                Ptr::new(p0 as *mut BytecodeRegisterOptimizerTest).emit_ldar(rt::same_bytes(p1))
            },
            emit_star: |p0, p1| unsafe {
                Ptr::new(p0 as *mut BytecodeRegisterOptimizerTest).emit_star(rt::same_bytes(p1))
            },
            emit_mov: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut BytecodeRegisterOptimizerTest).emit_mov(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            test_body: |p0| unsafe { (*p0).test_body() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(BytecodeRegisterOptimizerTestTemporaryNotEmittedTest, base.base_with_zone_mixin)
            as isize),
        type_info: ptr::null(),
        slots: TestWithIsolateAndZoneVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(BytecodeRegisterOptimizerTestTemporaryNotEmittedTest, base.base_with_zone_mixin))
                    .cast::<BytecodeRegisterOptimizerTestTemporaryNotEmittedTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(BytecodeRegisterOptimizerTestTemporaryNotEmittedTest, base.base_with_zone_mixin))
                    .cast::<BytecodeRegisterOptimizerTestTemporaryNotEmittedTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            BytecodeRegisterOptimizerTestTemporaryNotEmittedTest,
                            base.base_with_zone_mixin
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(BytecodeRegisterOptimizerTestTemporaryNotEmittedTest, base.base_with_zone_mixin))
                    .cast::<BytecodeRegisterOptimizerTestTemporaryNotEmittedTest>()
                    .test_body()
            },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTestReleasedRegisterUsedTest {
    pub base: BytecodeRegisterOptimizerTest,
}

rt::derives!(BytecodeRegisterOptimizerTestReleasedRegisterUsedTest, base: BytecodeRegisterOptimizerTest);

impl BytecodeRegisterOptimizerTestReleasedRegisterUsedTest {
    pub unsafe fn test_body(&self) {
        self.initialize(3, 1);
        self.optimizer()
            .prepare_for_bytecode::<{ Bytecode::LdaSmi as u8 }, { implicit_register_use::WRITE_ACCUMULATOR }>();
        let temp0 = self.new_temporary();
        let temp1 = self.new_temporary();
        self.optimizer().do_star(temp1);
        check_eq!(self.write_count(), 0, c"write_count() == 0u");
        self.optimizer()
            .prepare_for_bytecode::<{ Bytecode::LdaSmi as u8 }, { implicit_register_use::WRITE_ACCUMULATOR }>();
        check_eq!(self.write_count(), 1, c"write_count() == 1u");
        let _cmp = matches!(self.output().at(0).bytecode, Bytecode::Star);
        rt::check!(_cmp, v8_fatal, c"output()->at(0).bytecode == Bytecode::kStar");
        check_eq!(
            self.output().at(0).output.index(),
            temp1.index(),
            c"output()->at(0).output.index() == temp1.index()"
        );
        self.optimizer().do_mov(temp1, temp0);
        check_eq!(self.write_count(), 1, c"write_count() == 1u");
        self.release_temporaries(temp1);
        check_eq!(self.write_count(), 1, c"write_count() == 1u");
        self.optimizer().do_ldar(temp0);
        check_eq!(self.write_count(), 1, c"write_count() == 1u");
        self.optimizer()
            .prepare_for_bytecode::<{ Bytecode::Return as u8 }, { implicit_register_use::READ_ACCUMULATOR }>();
        check_eq!(self.write_count(), 2, c"write_count() == 2u");
        let _cmp = matches!(self.output().at(1).bytecode, Bytecode::Ldar);
        rt::check!(_cmp, v8_fatal, c"output()->at(1).bytecode == Bytecode::kLdar");
        check_eq!(self.output().at(1).input.index(), temp1.index(), c"output()->at(1).input.index() == temp1.index()");
    }
}

pub static BYTECODE_REGISTER_OPTIMIZER_TEST_RELEASED_REGISTER_USED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_register_optimizer_test_released_register_used_test_test_info() {
    *BYTECODE_REGISTER_OPTIMIZER_TEST_RELEASED_REGISTER_USED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeRegisterOptimizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReleasedRegisterUsed".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 109)).0), get_type_id_bytecode_register_optimizer_test(), SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".p(), 109), SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".p(), 109), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeRegisterOptimizerTestReleasedRegisterUsedTest>(TestFactoryImpl::<BytecodeRegisterOptimizerTestReleasedRegisterUsedTest>::new_bytecode_register_optimizer_test_released_register_used_test())).0).release().cast())
    };
}

impl BytecodeRegisterOptimizerTestReleasedRegisterUsedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeRegisterOptimizerTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_RELEASED_REGISTER_USED_TEST_VTABLE));
        self.m().base_with_zone_mixin.vptr =
            Ptr::new(rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_RELEASED_REGISTER_USED_TEST_VTABLE, 1));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeRegisterOptimizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTestReleasedRegisterUsedTestVtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterOptimizerTestReleasedRegisterUsedTest),
    pub delete: unsafe fn(*mut BytecodeRegisterOptimizerTestReleasedRegisterUsedTest),
    pub emit_ldar: unsafe fn(*mut BytecodeRegisterOptimizerTestReleasedRegisterUsedTest, u32),
    pub emit_star: unsafe fn(*mut BytecodeRegisterOptimizerTestReleasedRegisterUsedTest, u32),
    pub emit_mov: unsafe fn(*mut BytecodeRegisterOptimizerTestReleasedRegisterUsedTest, u32, u32),
    pub test_body: unsafe fn(*mut BytecodeRegisterOptimizerTestReleasedRegisterUsedTest),
}

pub static BYTECODE_REGISTER_OPTIMIZER_TEST_RELEASED_REGISTER_USED_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeRegisterOptimizerTestReleasedRegisterUsedTestVtable>,
    rt::VTable<TestWithIsolateAndZoneVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BytecodeRegisterOptimizerTestReleasedRegisterUsedTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            emit_ldar: |p0, p1| unsafe {
                Ptr::new(p0 as *mut BytecodeRegisterOptimizerTest).emit_ldar(rt::same_bytes(p1))
            },
            emit_star: |p0, p1| unsafe {
                Ptr::new(p0 as *mut BytecodeRegisterOptimizerTest).emit_star(rt::same_bytes(p1))
            },
            emit_mov: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut BytecodeRegisterOptimizerTest).emit_mov(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            test_body: |p0| unsafe { (*p0).test_body() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(BytecodeRegisterOptimizerTestReleasedRegisterUsedTest, base.base_with_zone_mixin)
            as isize),
        type_info: ptr::null(),
        slots: TestWithIsolateAndZoneVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(BytecodeRegisterOptimizerTestReleasedRegisterUsedTest, base.base_with_zone_mixin))
                    .cast::<BytecodeRegisterOptimizerTestReleasedRegisterUsedTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(BytecodeRegisterOptimizerTestReleasedRegisterUsedTest, base.base_with_zone_mixin))
                    .cast::<BytecodeRegisterOptimizerTestReleasedRegisterUsedTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            BytecodeRegisterOptimizerTestReleasedRegisterUsedTest,
                            base.base_with_zone_mixin
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(BytecodeRegisterOptimizerTestReleasedRegisterUsedTest, base.base_with_zone_mixin))
                    .cast::<BytecodeRegisterOptimizerTestReleasedRegisterUsedTest>()
                    .test_body()
            },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest {
    pub base: BytecodeRegisterOptimizerTest,
}

rt::derives!(BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest, base: BytecodeRegisterOptimizerTest);

impl BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest {
    pub unsafe fn test_body(&self) {
        self.initialize(3, 1);
        self.optimizer()
            .prepare_for_bytecode::<{ Bytecode::LdaSmi as u8 }, { implicit_register_use::WRITE_ACCUMULATOR }>();
        let temp0 = self.new_temporary();
        let temp1 = self.new_temporary();
        self.optimizer().do_star(temp0);
        check_eq!(self.write_count(), 0, c"write_count() == 0u");
        self.optimizer().do_star(temp1);
        check_eq!(self.write_count(), 0, c"write_count() == 0u");
        self.release_temporaries(temp1);
        self.optimizer().flush();
        check_eq!(self.write_count(), 1, c"write_count() == 1u");
        let _cmp = matches!(self.output().at(0).bytecode, Bytecode::Star);
        rt::check!(_cmp, v8_fatal, c"output()->at(0).bytecode == Bytecode::kStar");
        check_eq!(
            self.output().at(0).output.index(),
            temp0.index(),
            c"output()->at(0).output.index() == temp0.index()"
        );
    }
}

pub static BYTECODE_REGISTER_OPTIMIZER_TEST_RELEASED_REGISTER_NOT_FLUSHED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_register_optimizer_test_released_register_not_flushed_test_test_info() {
    *BYTECODE_REGISTER_OPTIMIZER_TEST_RELEASED_REGISTER_NOT_FLUSHED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeRegisterOptimizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReleasedRegisterNotFlushed".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 138)).0), get_type_id_bytecode_register_optimizer_test(), SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".p(), 138), SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".p(), 138), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest>(TestFactoryImpl::<BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest>::new_bytecode_register_optimizer_test_released_register_not_flushed_test())).0).release().cast())
    };
}

impl BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeRegisterOptimizerTest::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_RELEASED_REGISTER_NOT_FLUSHED_TEST_VTABLE));
        self.m().base_with_zone_mixin.vptr =
            Ptr::new(rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_RELEASED_REGISTER_NOT_FLUSHED_TEST_VTABLE, 1));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeRegisterOptimizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTestVtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest),
    pub delete: unsafe fn(*mut BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest),
    pub emit_ldar: unsafe fn(*mut BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest, u32),
    pub emit_star: unsafe fn(*mut BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest, u32),
    pub emit_mov: unsafe fn(*mut BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest, u32, u32),
    pub test_body: unsafe fn(*mut BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest),
}

pub static BYTECODE_REGISTER_OPTIMIZER_TEST_RELEASED_REGISTER_NOT_FLUSHED_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTestVtable>,
    rt::VTable<TestWithIsolateAndZoneVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            emit_ldar: |p0, p1| unsafe {
                Ptr::new(p0 as *mut BytecodeRegisterOptimizerTest).emit_ldar(rt::same_bytes(p1))
            },
            emit_star: |p0, p1| unsafe {
                Ptr::new(p0 as *mut BytecodeRegisterOptimizerTest).emit_star(rt::same_bytes(p1))
            },
            emit_mov: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut BytecodeRegisterOptimizerTest).emit_mov(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            test_body: |p0| unsafe { (*p0).test_body() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest,
            base.base_with_zone_mixin
        ) as isize),
        type_info: ptr::null(),
        slots: TestWithIsolateAndZoneVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest,
                        base.base_with_zone_mixin
                    ))
                    .cast::<BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest,
                        base.base_with_zone_mixin
                    ))
                    .cast::<BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest,
                            base.base_with_zone_mixin
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest,
                        base.base_with_zone_mixin
                    ))
                    .cast::<BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest>()
                    .test_body()
            },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest {
    pub base: BytecodeRegisterOptimizerTest,
}

rt::derives!(BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest, base: BytecodeRegisterOptimizerTest);

impl BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest {
    pub unsafe fn test_body(&self) {
        self.initialize(3, 1);
        let parameter = Register::from_parameter_index(1);
        self.optimizer().do_ldar(parameter);
        check_eq!(self.write_count(), 0, c"write_count() == 0u");
        let local = Register::new(0);
        self.optimizer().do_star(local);
        check_eq!(self.write_count(), 1, c"write_count() == 1u");
        let _cmp = matches!(self.output().at(0).bytecode, Bytecode::Mov);
        rt::check!(_cmp, v8_fatal, c"output()->at(0).bytecode == Bytecode::kMov");
        check_eq!(
            self.output().at(0).input.index(),
            parameter.index(),
            c"output()->at(0).input.index() == parameter.index()"
        );
        check_eq!(
            self.output().at(0).output.index(),
            local.index(),
            c"output()->at(0).output.index() == local.index()"
        );
        self.optimizer()
            .prepare_for_bytecode::<{ Bytecode::Return as u8 }, { implicit_register_use::READ_ACCUMULATOR }>();
        check_eq!(self.write_count(), 2, c"write_count() == 2u");
        let _cmp = matches!(self.output().at(1).bytecode, Bytecode::Ldar);
        rt::check!(_cmp, v8_fatal, c"output()->at(1).bytecode == Bytecode::kLdar");
        check_eq!(self.output().at(1).input.index(), local.index(), c"output()->at(1).input.index() == local.index()");
    }
}

pub static BYTECODE_REGISTER_OPTIMIZER_TEST_STORES_TO_LOCALS_IMMEDIATE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_register_optimizer_test_stores_to_locals_immediate_test_test_info() {
    *BYTECODE_REGISTER_OPTIMIZER_TEST_STORES_TO_LOCALS_IMMEDIATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeRegisterOptimizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"StoresToLocalsImmediate".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 156)).0), get_type_id_bytecode_register_optimizer_test(), SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".p(), 156), SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".p(), 156), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeRegisterOptimizerTestStoresToLocalsImmediateTest>(TestFactoryImpl::<BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest>::new_bytecode_register_optimizer_test_stores_to_locals_immediate_test())).0).release().cast())
    };
}

impl BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeRegisterOptimizerTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_STORES_TO_LOCALS_IMMEDIATE_TEST_VTABLE));
        self.m().base_with_zone_mixin.vptr =
            Ptr::new(rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_STORES_TO_LOCALS_IMMEDIATE_TEST_VTABLE, 1));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeRegisterOptimizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTestStoresToLocalsImmediateTestVtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest),
    pub delete: unsafe fn(*mut BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest),
    pub emit_ldar: unsafe fn(*mut BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest, u32),
    pub emit_star: unsafe fn(*mut BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest, u32),
    pub emit_mov: unsafe fn(*mut BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest, u32, u32),
    pub test_body: unsafe fn(*mut BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest),
}

pub static BYTECODE_REGISTER_OPTIMIZER_TEST_STORES_TO_LOCALS_IMMEDIATE_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeRegisterOptimizerTestStoresToLocalsImmediateTestVtable>,
    rt::VTable<TestWithIsolateAndZoneVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BytecodeRegisterOptimizerTestStoresToLocalsImmediateTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            emit_ldar: |p0, p1| unsafe {
                Ptr::new(p0 as *mut BytecodeRegisterOptimizerTest).emit_ldar(rt::same_bytes(p1))
            },
            emit_star: |p0, p1| unsafe {
                Ptr::new(p0 as *mut BytecodeRegisterOptimizerTest).emit_star(rt::same_bytes(p1))
            },
            emit_mov: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut BytecodeRegisterOptimizerTest).emit_mov(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            test_body: |p0| unsafe { (*p0).test_body() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest, base.base_with_zone_mixin)
            as isize),
        type_info: ptr::null(),
        slots: TestWithIsolateAndZoneVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest,
                        base.base_with_zone_mixin
                    ))
                    .cast::<BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest,
                        base.base_with_zone_mixin
                    ))
                    .cast::<BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest,
                            base.base_with_zone_mixin
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest,
                        base.base_with_zone_mixin
                    ))
                    .cast::<BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest>()
                    .test_body()
            },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest {
    pub base: BytecodeRegisterOptimizerTest,
}

rt::derives!(BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest, base: BytecodeRegisterOptimizerTest);

impl BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest {
    pub unsafe fn test_body(&self) {
        self.initialize(3, 1);
        let parameter = Register::from_parameter_index(1);
        let temp0 = self.new_temporary();
        let temp1 = self.new_temporary();
        self.optimizer().do_mov(parameter, temp0);
        self.optimizer().do_mov(parameter, temp1);
        check_eq!(self.write_count(), 0, c"write_count() == 0u");
        let reg = self.optimizer().get_input_register(temp0);
        let reg_list = self.optimizer().get_input_register_list(BytecodeUtils::new_register_list(temp0.index(), 1));
        check_eq!(self.write_count(), 0, c"write_count() == 0u");
        check_eq!(parameter.index(), reg.index(), c"parameter.index() == reg.index()");
        check_eq!(
            parameter.index(),
            reg_list.first_register().index(),
            c"parameter.index() == reg_list.first_register().index()"
        );
        check_eq!(1, reg_list.register_count(), c"1 == reg_list.register_count()");
    }
}

pub static BYTECODE_REGISTER_OPTIMIZER_TEST_SINGLE_TEMPORARY_NOT_MATERIALIZED_FOR_INPUT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_bytecode_register_optimizer_test_single_temporary_not_materialized_for_input_test_test_info() {
    *BYTECODE_REGISTER_OPTIMIZER_TEST_SINGLE_TEMPORARY_NOT_MATERIALIZED_FOR_INPUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeRegisterOptimizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleTemporaryNotMaterializedForInput".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 176)).0), get_type_id_bytecode_register_optimizer_test(), SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".p(), 176), SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".p(), 176), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest>(TestFactoryImpl::<BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest>::new_bytecode_register_optimizer_test_single_temporary_not_materialized_for_input_test())).0).release().cast())
    };
}

impl BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeRegisterOptimizerTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(
            BYTECODE_REGISTER_OPTIMIZER_TEST_SINGLE_TEMPORARY_NOT_MATERIALIZED_FOR_INPUT_TEST_VTABLE
        ));
        self.m().base_with_zone_mixin.vptr = Ptr::new(rt::table!(
            BYTECODE_REGISTER_OPTIMIZER_TEST_SINGLE_TEMPORARY_NOT_MATERIALIZED_FOR_INPUT_TEST_VTABLE,
            1
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeRegisterOptimizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTestVtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest),
    pub delete: unsafe fn(*mut BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest),
    pub emit_ldar: unsafe fn(*mut BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest, u32),
    pub emit_star: unsafe fn(*mut BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest, u32),
    pub emit_mov: unsafe fn(*mut BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest, u32, u32),
    pub test_body: unsafe fn(*mut BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest),
}

pub static BYTECODE_REGISTER_OPTIMIZER_TEST_SINGLE_TEMPORARY_NOT_MATERIALIZED_FOR_INPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTestVtable>,
    rt::VTable<TestWithIsolateAndZoneVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            emit_ldar: |p0, p1| unsafe {
                Ptr::new(p0 as *mut BytecodeRegisterOptimizerTest).emit_ldar(rt::same_bytes(p1))
            },
            emit_star: |p0, p1| unsafe {
                Ptr::new(p0 as *mut BytecodeRegisterOptimizerTest).emit_star(rt::same_bytes(p1))
            },
            emit_mov: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut BytecodeRegisterOptimizerTest).emit_mov(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            test_body: |p0| unsafe { (*p0).test_body() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest,
            base.base_with_zone_mixin
        ) as isize),
        type_info: ptr::null(),
        slots: TestWithIsolateAndZoneVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest,
                        base.base_with_zone_mixin
                    ))
                    .cast::<BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest,
                        base.base_with_zone_mixin
                    ))
                    .cast::<BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest,
                            base.base_with_zone_mixin
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest,
                        base.base_with_zone_mixin
                    ))
                    .cast::<BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest>()
                    .test_body()
            },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest {
    pub base: BytecodeRegisterOptimizerTest,
}

rt::derives!(BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest, base: BytecodeRegisterOptimizerTest);

impl BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest {
    pub unsafe fn test_body(&self) {
        self.initialize(3, 1);
        let parameter = Register::from_parameter_index(1);
        let temp0 = self.new_temporary();
        let temp1 = self.new_temporary();
        self.optimizer()
            .prepare_for_bytecode::<{ Bytecode::LdaSmi as u8 }, { implicit_register_use::WRITE_ACCUMULATOR }>();
        self.optimizer().do_star(temp0);
        self.optimizer().do_mov(parameter, temp1);
        check_eq!(self.write_count(), 0, c"write_count() == 0u");
        self.optimizer()
            .prepare_for_bytecode::<{ Bytecode::CallJSRuntime as u8 }, { implicit_register_use::WRITE_ACCUMULATOR }>();
        let reg_list = self.optimizer().get_input_register_list(BytecodeUtils::new_register_list(temp0.index(), 2));
        check_eq!(
            temp0.index(),
            reg_list.first_register().index(),
            c"temp0.index() == reg_list.first_register().index()"
        );
        check_eq!(2, reg_list.register_count(), c"2 == reg_list.register_count()");
        check_eq!(self.write_count(), 2, c"write_count() == 2u");
        let _cmp = matches!(self.output().at(0).bytecode, Bytecode::Star);
        rt::check!(_cmp, v8_fatal, c"output()->at(0).bytecode == Bytecode::kStar");
        check_eq!(
            self.output().at(0).output.index(),
            temp0.index(),
            c"output()->at(0).output.index() == temp0.index()"
        );
        let _cmp = matches!(self.output().at(1).bytecode, Bytecode::Mov);
        rt::check!(_cmp, v8_fatal, c"output()->at(1).bytecode == Bytecode::kMov");
        check_eq!(
            self.output().at(1).input.index(),
            parameter.index(),
            c"output()->at(1).input.index() == parameter.index()"
        );
        check_eq!(
            self.output().at(1).output.index(),
            temp1.index(),
            c"output()->at(1).output.index() == temp1.index()"
        );
    }
}

pub static BYTECODE_REGISTER_OPTIMIZER_TEST_RANGE_OF_TEMPORARIES_MATERIALIZED_FOR_INPUT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_bytecode_register_optimizer_test_range_of_temporaries_materialized_for_input_test_test_info() {
    *BYTECODE_REGISTER_OPTIMIZER_TEST_RANGE_OF_TEMPORARIES_MATERIALIZED_FOR_INPUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeRegisterOptimizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"RangeOfTemporariesMaterializedForInput".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 194)).0), get_type_id_bytecode_register_optimizer_test(), SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".p(), 194), SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".p(), 194), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest>(TestFactoryImpl::<BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest>::new_bytecode_register_optimizer_test_range_of_temporaries_materialized_for_input_test())).0).release().cast())
    };
}

impl BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeRegisterOptimizerTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(
            BYTECODE_REGISTER_OPTIMIZER_TEST_RANGE_OF_TEMPORARIES_MATERIALIZED_FOR_INPUT_TEST_VTABLE
        ));
        self.m().base_with_zone_mixin.vptr = Ptr::new(rt::table!(
            BYTECODE_REGISTER_OPTIMIZER_TEST_RANGE_OF_TEMPORARIES_MATERIALIZED_FOR_INPUT_TEST_VTABLE,
            1
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeRegisterOptimizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTestVtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest),
    pub delete: unsafe fn(*mut BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest),
    pub emit_ldar: unsafe fn(*mut BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest, u32),
    pub emit_star: unsafe fn(*mut BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest, u32),
    pub emit_mov: unsafe fn(*mut BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest, u32, u32),
    pub test_body: unsafe fn(*mut BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest),
}

pub static BYTECODE_REGISTER_OPTIMIZER_TEST_RANGE_OF_TEMPORARIES_MATERIALIZED_FOR_INPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTestVtable>,
    rt::VTable<TestWithIsolateAndZoneVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            emit_ldar: |p0, p1| unsafe {
                Ptr::new(p0 as *mut BytecodeRegisterOptimizerTest).emit_ldar(rt::same_bytes(p1))
            },
            emit_star: |p0, p1| unsafe {
                Ptr::new(p0 as *mut BytecodeRegisterOptimizerTest).emit_star(rt::same_bytes(p1))
            },
            emit_mov: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut BytecodeRegisterOptimizerTest).emit_mov(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            test_body: |p0| unsafe { (*p0).test_body() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest,
            base.base_with_zone_mixin
        ) as isize),
        type_info: ptr::null(),
        slots: TestWithIsolateAndZoneVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest,
                        base.base_with_zone_mixin
                    ))
                    .cast::<BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest,
                        base.base_with_zone_mixin
                    ))
                    .cast::<BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest,
                            base.base_with_zone_mixin
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest,
                        base.base_with_zone_mixin
                    ))
                    .cast::<BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest>()
                    .test_body()
            },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
));
