// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-register-optimizer-unittest.cc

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
use crate::src::copies::base::logging::{cmp_eq_impl_bytecode, cmp_eq_impl_usize};
use crate::src::interpreter::bytecode_operands::implicit_register_use;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecode_register_allocator::BytecodeRegisterAllocator;
use crate::src::interpreter::bytecode_register_optimizer::{
    BytecodeRegisterOptimizer, BytecodeRegisterOptimizerBytecodeWriter,
};
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_bytecode_register_optimizer_test;
use crate::test_::unittests::interpreter::bytecode_utils::BytecodeUtils;
use crate::test_::unittests::test_utils::{TestWithIsolateAndZone, TestWithIsolateAndZoneVtable};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestInfo};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTest {
    pub base_bytecode_writer: BytecodeRegisterOptimizerBytecodeWriter,
    pub base_with_zone_mixin: TestWithIsolateAndZone,
    pub register_allocator: *mut BytecodeRegisterAllocator,
    pub register_optimizer: *mut BytecodeRegisterOptimizer,
    pub output: vector<RegisterTransfer, allocator<RegisterTransfer>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterTransfer {
    pub bytecode: Bytecode,
    pub input: Register,
    pub output: Register,
}

impl BytecodeRegisterOptimizerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut BytecodeRegisterOptimizerBytecodeWriter) = BytecodeRegisterOptimizerBytecodeWriter::new();
        TestWithIsolateAndZone::construct(rt::base_after::<BytecodeRegisterOptimizerBytecodeWriter, _, _>(this));
        (*this).base_bytecode_writer.vptr = rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_VTABLE);
        (*this).base_with_zone_mixin.base.base.base.base.base.vptr =
            rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_VTABLE, 1);
        (*this).output = vector::<RegisterTransfer, allocator<RegisterTransfer>>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_bytecode_writer.vptr = rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_VTABLE);
        (*this).base_with_zone_mixin.base.base.base.base.base.vptr =
            rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_VTABLE, 1);
        if !(*this).register_allocator.is_null() {
            rt::operator_delete((*this).register_allocator as *mut rt::c_void);
        }
        vector::<RegisterTransfer, allocator<RegisterTransfer>>::destroy(&raw mut (*this).output);
        TestWithIsolateAndZone::destroy(rt::base_after::<BytecodeRegisterOptimizerBytecodeWriter, _, _>(this));
        BytecodeRegisterOptimizerBytecodeWriter::destroy(this as *mut BytecodeRegisterOptimizerBytecodeWriter);
    }

    #[inline]
    pub unsafe fn initialize(this: *mut Self, number_of_parameters: i32, number_of_locals: i32) {
        (*this).register_allocator = rt::new_at(
            rt::operator_new(size_of::<BytecodeRegisterAllocator>()) as *mut BytecodeRegisterAllocator,
            BytecodeRegisterAllocator::new(number_of_locals),
        );
        (*this).register_optimizer = Zone::make_bytecode_register_optimizer(
            TestWithIsolateAndZone::zone(rt::base_after::<BytecodeRegisterOptimizerBytecodeWriter, _, _>(this)),
            TestWithIsolateAndZone::zone(rt::base_after::<BytecodeRegisterOptimizerBytecodeWriter, _, _>(this)),
            (*this).register_allocator,
            number_of_locals,
            number_of_parameters,
            this as *mut BytecodeRegisterOptimizerBytecodeWriter,
        );
    }

    #[inline]
    pub unsafe fn emit_ldar(this: *mut Self, input: Register) {
        vector::<RegisterTransfer, allocator<RegisterTransfer>>::push_back_move(
            &raw mut (*this).output,
            RegisterTransfer { bytecode: Bytecode::Ldar, input, output: Register::new(Register::INVALID_INDEX) },
        );
    }

    #[inline]
    pub unsafe fn emit_star(this: *mut Self, output: Register) {
        vector::<RegisterTransfer, allocator<RegisterTransfer>>::push_back_move(
            &raw mut (*this).output,
            RegisterTransfer { bytecode: Bytecode::Star, input: Register::new(Register::INVALID_INDEX), output },
        );
    }

    #[inline]
    pub unsafe fn emit_mov(this: *mut Self, input: Register, output: Register) {
        vector::<RegisterTransfer, allocator<RegisterTransfer>>::push_back_move(
            &raw mut (*this).output,
            RegisterTransfer { bytecode: Bytecode::Mov, input, output },
        );
    }

    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut BytecodeRegisterAllocator { (*this).register_allocator }

    #[inline]
    pub unsafe fn optimizer(this: *mut Self) -> *mut BytecodeRegisterOptimizer { (*this).register_optimizer }

    #[inline]
    pub unsafe fn new_temporary(this: *mut Self) -> Register {
        BytecodeRegisterAllocator::new_register(Self::allocator(this))
    }

    #[inline]
    pub unsafe fn release_temporaries(this: *mut Self, reg: Register) {
        BytecodeRegisterAllocator::release_registers(Self::allocator(this), reg.index());
    }

    #[inline]
    pub unsafe fn write_count(this: *const Self) -> usize {
        vector::<RegisterTransfer, allocator<RegisterTransfer>>::size(&raw const (*this).output)
    }

    #[inline]
    pub unsafe fn output(this: *mut Self) -> *const vector<RegisterTransfer, allocator<RegisterTransfer>> {
        &raw const (*this).output
    }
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
        type_info: std::ptr::null(),
        slots: BytecodeRegisterOptimizerTestVtable {
            destroy: BytecodeRegisterOptimizerTest::destroy,
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            emit_ldar: |p0, p1| unsafe { BytecodeRegisterOptimizerTest::emit_ldar(p0, rt::same_bytes(p1)) },
            emit_star: |p0, p1| unsafe { BytecodeRegisterOptimizerTest::emit_star(p0, rt::same_bytes(p1)) },
            emit_mov: |p0, p1, p2| unsafe {
                BytecodeRegisterOptimizerTest::emit_mov(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(BytecodeRegisterOptimizerTest, base_with_zone_mixin) as isize),
        type_info: std::ptr::null(),
        slots: TestWithIsolateAndZoneVtable {
            destroy: |p0| unsafe {
                BytecodeRegisterOptimizerTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(BytecodeRegisterOptimizerTest, base_with_zone_mixin))
                        as *mut BytecodeRegisterOptimizerTest,
                )
            },
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(BytecodeRegisterOptimizerTest, base_with_zone_mixin))
                        as *mut BytecodeRegisterOptimizerTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(BytecodeRegisterOptimizerTest, base_with_zone_mixin))
                        as *mut rt::c_void,
                );
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
));

// Sanity tests.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest {
    pub base: BytecodeRegisterOptimizerTest,
}

impl BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest {
    pub unsafe fn test_body(this: *mut Self) {
        BytecodeRegisterOptimizerTest::initialize(this as *mut BytecodeRegisterOptimizerTest, 1, 1);
        let temp = BytecodeRegisterOptimizerTest::new_temporary(this as *mut BytecodeRegisterOptimizerTest);
        BytecodeRegisterOptimizer::do_star(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            temp,
        );
        let _cmp = cmp_eq_impl_usize(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"write_count() == 0u");
        BytecodeRegisterOptimizer::flush(BytecodeRegisterOptimizerTest::optimizer(
            this as *mut BytecodeRegisterOptimizerTest,
        ));
        let _cmp = cmp_eq_impl_usize(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            1,
        );
        rt::check!(_cmp, v8_fatal, c"write_count() == 1u");
        let _cmp = cmp_eq_impl_bytecode(
            (*vector::<RegisterTransfer, allocator<RegisterTransfer>>::at(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0,
            ))
            .bytecode,
            Bytecode::Star,
        );
        rt::check!(_cmp, v8_fatal, c"output()->at(0).bytecode == Bytecode::kStar");
        check_eq!(
            (*vector::<RegisterTransfer, allocator<RegisterTransfer>>::at(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0
            ))
            .output
            .index(),
            temp.index(),
            c"output()->at(0).output.index() == temp.index()"
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"BytecodeRegisterOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"TemporaryMaterializedForFlush".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                68,
            ))
            .0,
            get_type_id_bytecode_register_optimizer_test(),
            SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                68,
            ),
            SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                68,
            ),
            UniquePtrBytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest>,
                        UniquePtrBytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest,
                    >(TestFactoryImpl::<
                        BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest,
                    >::new_bytecode_register_optimizer_test_temporary_materialized_for_flush_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeRegisterOptimizerTest::construct(this as *mut BytecodeRegisterOptimizerTest);
        (*this).base.base_bytecode_writer.vptr =
            rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_TEMPORARY_MATERIALIZED_FOR_FLUSH_TEST_VTABLE);
        (*this).base.base_with_zone_mixin.base.base.base.base.base.vptr =
            rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_TEMPORARY_MATERIALIZED_FOR_FLUSH_TEST_VTABLE, 1);
        // Sanity tests.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeRegisterOptimizerTest::destroy(this as *mut BytecodeRegisterOptimizerTest);
    }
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
        type_info: std::ptr::null(),
        slots: BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTestVtable {
            destroy: BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest::destroy,
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            emit_ldar: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::emit_ldar(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            emit_star: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::emit_star(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            emit_mov: |p0, p1, p2| unsafe {
                BytecodeRegisterOptimizerTest::emit_mov(
                    p0 as *mut BytecodeRegisterOptimizerTest,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            test_body: BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest::test_body,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest,
            base.base_with_zone_mixin
        ) as isize),
        type_info: std::ptr::null(),
        slots: TestWithIsolateAndZoneVtable {
            destroy: |p0| unsafe {
                BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest::destroy((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest,
                    base.base_with_zone_mixin
                ))
                    as *mut BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest)
            },
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(
                        BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest,
                        base.base_with_zone_mixin
                    )) as *mut BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest,
                );
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest,
                    base.base_with_zone_mixin
                )) as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| unsafe {
                BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest::test_body((p0 as *mut u8).sub(
                    offset_of!(
                        BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest,
                        base.base_with_zone_mixin
                    ),
                )
                    as *mut BytecodeRegisterOptimizerTestTemporaryMaterializedForFlushTest)
            },
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest {
    pub base: BytecodeRegisterOptimizerTest,
}

impl BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest {
    pub unsafe fn test_body(this: *mut Self) {
        BytecodeRegisterOptimizerTest::initialize(this as *mut BytecodeRegisterOptimizerTest, 1, 1);
        let temp = BytecodeRegisterOptimizerTest::new_temporary(this as *mut BytecodeRegisterOptimizerTest);
        BytecodeRegisterOptimizer::do_star(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            temp,
        );
        let _cmp = cmp_eq_impl_usize(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"write_count() == 0u");
        BytecodeRegisterOptimizer::prepare_for_bytecode::<{ Bytecode::Jump as u8 }, { implicit_register_use::NONE }>(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
        );
        let _cmp = cmp_eq_impl_usize(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            1,
        );
        rt::check!(_cmp, v8_fatal, c"write_count() == 1u");
        let _cmp = cmp_eq_impl_bytecode(
            (*vector::<RegisterTransfer, allocator<RegisterTransfer>>::at(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0,
            ))
            .bytecode,
            Bytecode::Star,
        );
        rt::check!(_cmp, v8_fatal, c"output()->at(0).bytecode == Bytecode::kStar");
        check_eq!(
            (*vector::<RegisterTransfer, allocator<RegisterTransfer>>::at(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0
            ))
            .output
            .index(),
            temp.index(),
            c"output()->at(0).output.index() == temp.index()"
        );
    }
}

pub static BYTECODE_REGISTER_OPTIMIZER_TEST_TEMPORARY_MATERIALIZED_FOR_JUMP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_register_optimizer_test_temporary_materialized_for_jump_test_test_info() {
    *BYTECODE_REGISTER_OPTIMIZER_TEST_TEMPORARY_MATERIALIZED_FOR_JUMP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"BytecodeRegisterOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"TemporaryMaterializedForJump".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                79,
            ))
            .0,
            get_type_id_bytecode_register_optimizer_test(),
            SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                79,
            ),
            SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                79,
            ),
            UniquePtrBytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest>,
                        UniquePtrBytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest,
                    >(TestFactoryImpl::<
                        BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest,
                    >::new_bytecode_register_optimizer_test_temporary_materialized_for_jump_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeRegisterOptimizerTest::construct(this as *mut BytecodeRegisterOptimizerTest);
        (*this).base.base_bytecode_writer.vptr =
            rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_TEMPORARY_MATERIALIZED_FOR_JUMP_TEST_VTABLE);
        (*this).base.base_with_zone_mixin.base.base.base.base.base.vptr =
            rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_TEMPORARY_MATERIALIZED_FOR_JUMP_TEST_VTABLE, 1);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeRegisterOptimizerTest::destroy(this as *mut BytecodeRegisterOptimizerTest);
    }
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
        type_info: std::ptr::null(),
        slots: BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTestVtable {
            destroy: BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest::destroy,
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            emit_ldar: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::emit_ldar(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            emit_star: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::emit_star(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            emit_mov: |p0, p1, p2| unsafe {
                BytecodeRegisterOptimizerTest::emit_mov(
                    p0 as *mut BytecodeRegisterOptimizerTest,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            test_body: BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest::test_body,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest,
            base.base_with_zone_mixin
        ) as isize),
        type_info: std::ptr::null(),
        slots: TestWithIsolateAndZoneVtable {
            destroy: |p0| unsafe {
                BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest::destroy((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest,
                    base.base_with_zone_mixin
                ))
                    as *mut BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest)
            },
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest::destroy((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest,
                    base.base_with_zone_mixin
                ))
                    as *mut BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest,
                    base.base_with_zone_mixin
                )) as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| unsafe {
                BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest::test_body((p0 as *mut u8).sub(
                    offset_of!(
                        BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest,
                        base.base_with_zone_mixin
                    ),
                )
                    as *mut BytecodeRegisterOptimizerTestTemporaryMaterializedForJumpTest)
            },
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
));

// Basic Register Optimizations

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTestTemporaryNotEmittedTest {
    pub base: BytecodeRegisterOptimizerTest,
}

impl BytecodeRegisterOptimizerTestTemporaryNotEmittedTest {
    pub unsafe fn test_body(this: *mut Self) {
        BytecodeRegisterOptimizerTest::initialize(this as *mut BytecodeRegisterOptimizerTest, 3, 1);
        let parameter = Register::from_parameter_index(1);
        BytecodeRegisterOptimizer::do_ldar(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            parameter,
        );
        let _cmp = cmp_eq_impl_usize(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"write_count() == 0u");
        let temp = BytecodeRegisterOptimizerTest::new_temporary(this as *mut BytecodeRegisterOptimizerTest);
        BytecodeRegisterOptimizer::do_star(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            temp,
        );
        BytecodeRegisterOptimizerTest::release_temporaries(this as *mut BytecodeRegisterOptimizerTest, temp);
        let _cmp = cmp_eq_impl_usize(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"write_count() == 0u");
        BytecodeRegisterOptimizer::prepare_for_bytecode::<
            { Bytecode::Return as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
        >(BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest));
        let _cmp = cmp_eq_impl_bytecode(
            (*vector::<RegisterTransfer, allocator<RegisterTransfer>>::at(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0,
            ))
            .bytecode,
            Bytecode::Ldar,
        );
        rt::check!(_cmp, v8_fatal, c"output()->at(0).bytecode == Bytecode::kLdar");
        check_eq!(
            (*vector::<RegisterTransfer, allocator<RegisterTransfer>>::at(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0
            ))
            .input
            .index(),
            parameter.index(),
            c"output()->at(0).input.index() == parameter.index()"
        );
    }
}

pub static BYTECODE_REGISTER_OPTIMIZER_TEST_TEMPORARY_NOT_EMITTED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_register_optimizer_test_temporary_not_emitted_test_test_info() {
    *BYTECODE_REGISTER_OPTIMIZER_TEST_TEMPORARY_NOT_EMITTED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"BytecodeRegisterOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"TemporaryNotEmitted".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                93,
            ))
            .0,
            get_type_id_bytecode_register_optimizer_test(),
            SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                93,
            ),
            SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                93,
            ),
            UniquePtrBytecodeRegisterOptimizerTestTemporaryNotEmittedTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<BytecodeRegisterOptimizerTestTemporaryNotEmittedTest>,
                    UniquePtrBytecodeRegisterOptimizerTestTemporaryNotEmittedTest,
                >(TestFactoryImpl::<
                    BytecodeRegisterOptimizerTestTemporaryNotEmittedTest,
                >::new_bytecode_register_optimizer_test_temporary_not_emitted_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeRegisterOptimizerTestTemporaryNotEmittedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeRegisterOptimizerTest::construct(this as *mut BytecodeRegisterOptimizerTest);
        (*this).base.base_bytecode_writer.vptr =
            rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_TEMPORARY_NOT_EMITTED_TEST_VTABLE);
        (*this).base.base_with_zone_mixin.base.base.base.base.base.vptr =
            rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_TEMPORARY_NOT_EMITTED_TEST_VTABLE, 1);
        // Basic Register Optimizations
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeRegisterOptimizerTest::destroy(this as *mut BytecodeRegisterOptimizerTest);
    }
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
        type_info: std::ptr::null(),
        slots: BytecodeRegisterOptimizerTestTemporaryNotEmittedTestVtable {
            destroy: BytecodeRegisterOptimizerTestTemporaryNotEmittedTest::destroy,
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTestTemporaryNotEmittedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            emit_ldar: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::emit_ldar(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            emit_star: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::emit_star(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            emit_mov: |p0, p1, p2| unsafe {
                BytecodeRegisterOptimizerTest::emit_mov(
                    p0 as *mut BytecodeRegisterOptimizerTest,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            test_body: BytecodeRegisterOptimizerTestTemporaryNotEmittedTest::test_body,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(BytecodeRegisterOptimizerTestTemporaryNotEmittedTest, base.base_with_zone_mixin)
            as isize),
        type_info: std::ptr::null(),
        slots: TestWithIsolateAndZoneVtable {
            destroy: |p0| unsafe {
                BytecodeRegisterOptimizerTestTemporaryNotEmittedTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(
                        BytecodeRegisterOptimizerTestTemporaryNotEmittedTest,
                        base.base_with_zone_mixin
                    )) as *mut BytecodeRegisterOptimizerTestTemporaryNotEmittedTest,
                )
            },
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTestTemporaryNotEmittedTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(
                        BytecodeRegisterOptimizerTestTemporaryNotEmittedTest,
                        base.base_with_zone_mixin
                    )) as *mut BytecodeRegisterOptimizerTestTemporaryNotEmittedTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(
                        BytecodeRegisterOptimizerTestTemporaryNotEmittedTest,
                        base.base_with_zone_mixin
                    )) as *mut rt::c_void,
                );
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| unsafe {
                BytecodeRegisterOptimizerTestTemporaryNotEmittedTest::test_body(
                    (p0 as *mut u8).sub(offset_of!(
                        BytecodeRegisterOptimizerTestTemporaryNotEmittedTest,
                        base.base_with_zone_mixin
                    )) as *mut BytecodeRegisterOptimizerTestTemporaryNotEmittedTest,
                )
            },
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTestReleasedRegisterUsedTest {
    pub base: BytecodeRegisterOptimizerTest,
}

impl BytecodeRegisterOptimizerTestReleasedRegisterUsedTest {
    pub unsafe fn test_body(this: *mut Self) {
        BytecodeRegisterOptimizerTest::initialize(this as *mut BytecodeRegisterOptimizerTest, 3, 1);
        BytecodeRegisterOptimizer::prepare_for_bytecode::<
            { Bytecode::LdaSmi as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
        >(BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest));
        let temp0 = BytecodeRegisterOptimizerTest::new_temporary(this as *mut BytecodeRegisterOptimizerTest);
        let temp1 = BytecodeRegisterOptimizerTest::new_temporary(this as *mut BytecodeRegisterOptimizerTest);
        BytecodeRegisterOptimizer::do_star(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            temp1,
        );
        let _cmp = cmp_eq_impl_usize(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"write_count() == 0u");
        BytecodeRegisterOptimizer::prepare_for_bytecode::<
            { Bytecode::LdaSmi as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
        >(BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest));
        let _cmp = cmp_eq_impl_usize(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            1,
        );
        rt::check!(_cmp, v8_fatal, c"write_count() == 1u");
        let _cmp = cmp_eq_impl_bytecode(
            (*vector::<RegisterTransfer, allocator<RegisterTransfer>>::at(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0,
            ))
            .bytecode,
            Bytecode::Star,
        );
        rt::check!(_cmp, v8_fatal, c"output()->at(0).bytecode == Bytecode::kStar");
        check_eq!(
            (*vector::<RegisterTransfer, allocator<RegisterTransfer>>::at(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0
            ))
            .output
            .index(),
            temp1.index(),
            c"output()->at(0).output.index() == temp1.index()"
        );
        BytecodeRegisterOptimizer::do_mov(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            temp1,
            temp0,
        );
        let _cmp = cmp_eq_impl_usize(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            1,
        );
        rt::check!(_cmp, v8_fatal, c"write_count() == 1u");
        BytecodeRegisterOptimizerTest::release_temporaries(this as *mut BytecodeRegisterOptimizerTest, temp1);
        let _cmp = cmp_eq_impl_usize(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            1,
        );
        rt::check!(_cmp, v8_fatal, c"write_count() == 1u");
        BytecodeRegisterOptimizer::do_ldar(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            temp0,
        );
        let _cmp = cmp_eq_impl_usize(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            1,
        );
        rt::check!(_cmp, v8_fatal, c"write_count() == 1u");
        BytecodeRegisterOptimizer::prepare_for_bytecode::<
            { Bytecode::Return as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
        >(BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest));
        let _cmp = cmp_eq_impl_usize(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            2,
        );
        rt::check!(_cmp, v8_fatal, c"write_count() == 2u");
        let _cmp = cmp_eq_impl_bytecode(
            (*vector::<RegisterTransfer, allocator<RegisterTransfer>>::at(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                1,
            ))
            .bytecode,
            Bytecode::Ldar,
        );
        rt::check!(_cmp, v8_fatal, c"output()->at(1).bytecode == Bytecode::kLdar");
        check_eq!(
            (*vector::<RegisterTransfer, allocator<RegisterTransfer>>::at(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                1
            ))
            .input
            .index(),
            temp1.index(),
            c"output()->at(1).input.index() == temp1.index()"
        );
    }
}

pub static BYTECODE_REGISTER_OPTIMIZER_TEST_RELEASED_REGISTER_USED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_register_optimizer_test_released_register_used_test_test_info() {
    *BYTECODE_REGISTER_OPTIMIZER_TEST_RELEASED_REGISTER_USED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"BytecodeRegisterOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ReleasedRegisterUsed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                109,
            ))
            .0,
            get_type_id_bytecode_register_optimizer_test(),
            SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                109,
            ),
            UniquePtrBytecodeRegisterOptimizerTestReleasedRegisterUsedTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<BytecodeRegisterOptimizerTestReleasedRegisterUsedTest>,
                    UniquePtrBytecodeRegisterOptimizerTestReleasedRegisterUsedTest,
                >(TestFactoryImpl::<
                    BytecodeRegisterOptimizerTestReleasedRegisterUsedTest,
                >::new_bytecode_register_optimizer_test_released_register_used_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeRegisterOptimizerTestReleasedRegisterUsedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeRegisterOptimizerTest::construct(this as *mut BytecodeRegisterOptimizerTest);
        (*this).base.base_bytecode_writer.vptr =
            rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_RELEASED_REGISTER_USED_TEST_VTABLE);
        (*this).base.base_with_zone_mixin.base.base.base.base.base.vptr =
            rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_RELEASED_REGISTER_USED_TEST_VTABLE, 1);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeRegisterOptimizerTest::destroy(this as *mut BytecodeRegisterOptimizerTest);
    }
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
        type_info: std::ptr::null(),
        slots: BytecodeRegisterOptimizerTestReleasedRegisterUsedTestVtable {
            destroy: BytecodeRegisterOptimizerTestReleasedRegisterUsedTest::destroy,
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTestReleasedRegisterUsedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            emit_ldar: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::emit_ldar(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            emit_star: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::emit_star(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            emit_mov: |p0, p1, p2| unsafe {
                BytecodeRegisterOptimizerTest::emit_mov(
                    p0 as *mut BytecodeRegisterOptimizerTest,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            test_body: BytecodeRegisterOptimizerTestReleasedRegisterUsedTest::test_body,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(BytecodeRegisterOptimizerTestReleasedRegisterUsedTest, base.base_with_zone_mixin)
            as isize),
        type_info: std::ptr::null(),
        slots: TestWithIsolateAndZoneVtable {
            destroy: |p0| unsafe {
                BytecodeRegisterOptimizerTestReleasedRegisterUsedTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(
                        BytecodeRegisterOptimizerTestReleasedRegisterUsedTest,
                        base.base_with_zone_mixin
                    )) as *mut BytecodeRegisterOptimizerTestReleasedRegisterUsedTest,
                )
            },
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTestReleasedRegisterUsedTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(
                        BytecodeRegisterOptimizerTestReleasedRegisterUsedTest,
                        base.base_with_zone_mixin
                    )) as *mut BytecodeRegisterOptimizerTestReleasedRegisterUsedTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(
                        BytecodeRegisterOptimizerTestReleasedRegisterUsedTest,
                        base.base_with_zone_mixin
                    )) as *mut rt::c_void,
                );
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| unsafe {
                BytecodeRegisterOptimizerTestReleasedRegisterUsedTest::test_body(
                    (p0 as *mut u8).sub(offset_of!(
                        BytecodeRegisterOptimizerTestReleasedRegisterUsedTest,
                        base.base_with_zone_mixin
                    )) as *mut BytecodeRegisterOptimizerTestReleasedRegisterUsedTest,
                )
            },
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest {
    pub base: BytecodeRegisterOptimizerTest,
}

impl BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest {
    pub unsafe fn test_body(this: *mut Self) {
        BytecodeRegisterOptimizerTest::initialize(this as *mut BytecodeRegisterOptimizerTest, 3, 1);
        BytecodeRegisterOptimizer::prepare_for_bytecode::<
            { Bytecode::LdaSmi as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
        >(BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest));
        let temp0 = BytecodeRegisterOptimizerTest::new_temporary(this as *mut BytecodeRegisterOptimizerTest);
        let temp1 = BytecodeRegisterOptimizerTest::new_temporary(this as *mut BytecodeRegisterOptimizerTest);
        BytecodeRegisterOptimizer::do_star(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            temp0,
        );
        let _cmp = cmp_eq_impl_usize(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"write_count() == 0u");
        BytecodeRegisterOptimizer::do_star(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            temp1,
        );
        let _cmp = cmp_eq_impl_usize(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"write_count() == 0u");
        BytecodeRegisterOptimizerTest::release_temporaries(this as *mut BytecodeRegisterOptimizerTest, temp1);
        BytecodeRegisterOptimizer::flush(BytecodeRegisterOptimizerTest::optimizer(
            this as *mut BytecodeRegisterOptimizerTest,
        ));
        let _cmp = cmp_eq_impl_usize(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            1,
        );
        rt::check!(_cmp, v8_fatal, c"write_count() == 1u");
        let _cmp = cmp_eq_impl_bytecode(
            (*vector::<RegisterTransfer, allocator<RegisterTransfer>>::at(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0,
            ))
            .bytecode,
            Bytecode::Star,
        );
        rt::check!(_cmp, v8_fatal, c"output()->at(0).bytecode == Bytecode::kStar");
        check_eq!(
            (*vector::<RegisterTransfer, allocator<RegisterTransfer>>::at(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0
            ))
            .output
            .index(),
            temp0.index(),
            c"output()->at(0).output.index() == temp0.index()"
        );
    }
}

pub static BYTECODE_REGISTER_OPTIMIZER_TEST_RELEASED_REGISTER_NOT_FLUSHED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_register_optimizer_test_released_register_not_flushed_test_test_info() {
    *BYTECODE_REGISTER_OPTIMIZER_TEST_RELEASED_REGISTER_NOT_FLUSHED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BytecodeRegisterOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ReleasedRegisterNotFlushed".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 138)).0, get_type_id_bytecode_register_optimizer_test(), SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(), 138), SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(), 138), UniquePtrBytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest>, UniquePtrBytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest>(TestFactoryImpl::<BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest>::new_bytecode_register_optimizer_test_released_register_not_flushed_test())).0) as *mut TestFactoryBase)
    };
}

impl BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeRegisterOptimizerTest::construct(this as *mut BytecodeRegisterOptimizerTest);
        (*this).base.base_bytecode_writer.vptr =
            rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_RELEASED_REGISTER_NOT_FLUSHED_TEST_VTABLE);
        (*this).base.base_with_zone_mixin.base.base.base.base.base.vptr =
            rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_RELEASED_REGISTER_NOT_FLUSHED_TEST_VTABLE, 1);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeRegisterOptimizerTest::destroy(this as *mut BytecodeRegisterOptimizerTest);
    }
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
        type_info: std::ptr::null(),
        slots: BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTestVtable {
            destroy: BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest::destroy,
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            emit_ldar: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::emit_ldar(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            emit_star: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::emit_star(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            emit_mov: |p0, p1, p2| unsafe {
                BytecodeRegisterOptimizerTest::emit_mov(
                    p0 as *mut BytecodeRegisterOptimizerTest,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            test_body: BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest::test_body,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest,
            base.base_with_zone_mixin
        ) as isize),
        type_info: std::ptr::null(),
        slots: TestWithIsolateAndZoneVtable {
            destroy: |p0| unsafe {
                BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest::destroy((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest,
                    base.base_with_zone_mixin
                ))
                    as *mut BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest)
            },
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest::destroy((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest,
                    base.base_with_zone_mixin
                ))
                    as *mut BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest,
                    base.base_with_zone_mixin
                )) as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| unsafe {
                BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest::test_body((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest,
                    base.base_with_zone_mixin
                ))
                    as *mut BytecodeRegisterOptimizerTestReleasedRegisterNotFlushedTest)
            },
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest {
    pub base: BytecodeRegisterOptimizerTest,
}

impl BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest {
    pub unsafe fn test_body(this: *mut Self) {
        BytecodeRegisterOptimizerTest::initialize(this as *mut BytecodeRegisterOptimizerTest, 3, 1);
        let parameter = Register::from_parameter_index(1);
        BytecodeRegisterOptimizer::do_ldar(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            parameter,
        );
        let _cmp = cmp_eq_impl_usize(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"write_count() == 0u");
        let local = Register::new(0);
        BytecodeRegisterOptimizer::do_star(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            local,
        );
        let _cmp = cmp_eq_impl_usize(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            1,
        );
        rt::check!(_cmp, v8_fatal, c"write_count() == 1u");
        let _cmp = cmp_eq_impl_bytecode(
            (*vector::<RegisterTransfer, allocator<RegisterTransfer>>::at(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0,
            ))
            .bytecode,
            Bytecode::Mov,
        );
        rt::check!(_cmp, v8_fatal, c"output()->at(0).bytecode == Bytecode::kMov");
        check_eq!(
            (*vector::<RegisterTransfer, allocator<RegisterTransfer>>::at(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0
            ))
            .input
            .index(),
            parameter.index(),
            c"output()->at(0).input.index() == parameter.index()"
        );
        check_eq!(
            (*vector::<RegisterTransfer, allocator<RegisterTransfer>>::at(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0
            ))
            .output
            .index(),
            local.index(),
            c"output()->at(0).output.index() == local.index()"
        );
        BytecodeRegisterOptimizer::prepare_for_bytecode::<
            { Bytecode::Return as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
        >(BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest));
        let _cmp = cmp_eq_impl_usize(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            2,
        );
        rt::check!(_cmp, v8_fatal, c"write_count() == 2u");
        let _cmp = cmp_eq_impl_bytecode(
            (*vector::<RegisterTransfer, allocator<RegisterTransfer>>::at(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                1,
            ))
            .bytecode,
            Bytecode::Ldar,
        );
        rt::check!(_cmp, v8_fatal, c"output()->at(1).bytecode == Bytecode::kLdar");
        check_eq!(
            (*vector::<RegisterTransfer, allocator<RegisterTransfer>>::at(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                1
            ))
            .input
            .index(),
            local.index(),
            c"output()->at(1).input.index() == local.index()"
        );
    }
}

pub static BYTECODE_REGISTER_OPTIMIZER_TEST_STORES_TO_LOCALS_IMMEDIATE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_register_optimizer_test_stores_to_locals_immediate_test_test_info() {
    *BYTECODE_REGISTER_OPTIMIZER_TEST_STORES_TO_LOCALS_IMMEDIATE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BytecodeRegisterOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"StoresToLocalsImmediate".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 156)).0, get_type_id_bytecode_register_optimizer_test(), SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(), 156), SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(), 156), UniquePtrBytecodeRegisterOptimizerTestStoresToLocalsImmediateTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest>, UniquePtrBytecodeRegisterOptimizerTestStoresToLocalsImmediateTest>(TestFactoryImpl::<BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest>::new_bytecode_register_optimizer_test_stores_to_locals_immediate_test())).0) as *mut TestFactoryBase)
    };
}

impl BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeRegisterOptimizerTest::construct(this as *mut BytecodeRegisterOptimizerTest);
        (*this).base.base_bytecode_writer.vptr =
            rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_STORES_TO_LOCALS_IMMEDIATE_TEST_VTABLE);
        (*this).base.base_with_zone_mixin.base.base.base.base.base.vptr =
            rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_STORES_TO_LOCALS_IMMEDIATE_TEST_VTABLE, 1);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeRegisterOptimizerTest::destroy(this as *mut BytecodeRegisterOptimizerTest);
    }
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
        type_info: std::ptr::null(),
        slots: BytecodeRegisterOptimizerTestStoresToLocalsImmediateTestVtable {
            destroy: BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest::destroy,
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            emit_ldar: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::emit_ldar(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            emit_star: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::emit_star(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            emit_mov: |p0, p1, p2| unsafe {
                BytecodeRegisterOptimizerTest::emit_mov(
                    p0 as *mut BytecodeRegisterOptimizerTest,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            test_body: BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest::test_body,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest, base.base_with_zone_mixin)
            as isize),
        type_info: std::ptr::null(),
        slots: TestWithIsolateAndZoneVtable {
            destroy: |p0| unsafe {
                BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest::destroy((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest,
                    base.base_with_zone_mixin
                ))
                    as *mut BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest)
            },
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest::destroy((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest,
                    base.base_with_zone_mixin
                ))
                    as *mut BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest,
                    base.base_with_zone_mixin
                )) as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| unsafe {
                BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest::test_body((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest,
                    base.base_with_zone_mixin
                ))
                    as *mut BytecodeRegisterOptimizerTestStoresToLocalsImmediateTest)
            },
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest {
    pub base: BytecodeRegisterOptimizerTest,
}

impl BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest {
    pub unsafe fn test_body(this: *mut Self) {
        BytecodeRegisterOptimizerTest::initialize(this as *mut BytecodeRegisterOptimizerTest, 3, 1);
        let parameter = Register::from_parameter_index(1);
        let temp0 = BytecodeRegisterOptimizerTest::new_temporary(this as *mut BytecodeRegisterOptimizerTest);
        let temp1 = BytecodeRegisterOptimizerTest::new_temporary(this as *mut BytecodeRegisterOptimizerTest);
        BytecodeRegisterOptimizer::do_mov(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            parameter,
            temp0,
        );
        BytecodeRegisterOptimizer::do_mov(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            parameter,
            temp1,
        );
        let _cmp = cmp_eq_impl_usize(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"write_count() == 0u");
        let reg = BytecodeRegisterOptimizer::get_input_register(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            temp0,
        );
        let reg_list = BytecodeRegisterOptimizer::get_input_register_list(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            BytecodeUtils::new_register_list(temp0.index(), 1),
        );
        let _cmp = cmp_eq_impl_usize(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"write_count() == 0u");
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
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_bytecode_register_optimizer_test_single_temporary_not_materialized_for_input_test_test_info() {
    *BYTECODE_REGISTER_OPTIMIZER_TEST_SINGLE_TEMPORARY_NOT_MATERIALIZED_FOR_INPUT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BytecodeRegisterOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SingleTemporaryNotMaterializedForInput".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 176)).0, get_type_id_bytecode_register_optimizer_test(), SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(), 176), SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(), 176), UniquePtrBytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest>, UniquePtrBytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest>(TestFactoryImpl::<BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest>::new_bytecode_register_optimizer_test_single_temporary_not_materialized_for_input_test())).0) as *mut TestFactoryBase)
    };
}

impl BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeRegisterOptimizerTest::construct(this as *mut BytecodeRegisterOptimizerTest);
        (*this).base.base_bytecode_writer.vptr =
            rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_SINGLE_TEMPORARY_NOT_MATERIALIZED_FOR_INPUT_TEST_VTABLE);
        (*this).base.base_with_zone_mixin.base.base.base.base.base.vptr =
            rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_SINGLE_TEMPORARY_NOT_MATERIALIZED_FOR_INPUT_TEST_VTABLE, 1);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeRegisterOptimizerTest::destroy(this as *mut BytecodeRegisterOptimizerTest);
    }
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
        type_info: std::ptr::null(),
        slots: BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTestVtable {
            destroy: BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest::destroy,
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            emit_ldar: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::emit_ldar(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            emit_star: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::emit_star(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            emit_mov: |p0, p1, p2| unsafe {
                BytecodeRegisterOptimizerTest::emit_mov(
                    p0 as *mut BytecodeRegisterOptimizerTest,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            test_body: BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest::test_body,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest,
            base.base_with_zone_mixin
        ) as isize),
        type_info: std::ptr::null(),
        slots: TestWithIsolateAndZoneVtable {
            destroy: |p0| unsafe {
                BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest,
                        base.base_with_zone_mixin
                    ),
                )
                    as *mut BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest)
            },
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest,
                        base.base_with_zone_mixin
                    ),
                )
                    as *mut BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest,
                    base.base_with_zone_mixin
                )) as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| unsafe {
                BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest::test_body((p0 as *mut u8).sub(
                    offset_of!(
                        BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest,
                        base.base_with_zone_mixin
                    ),
                )
                    as *mut BytecodeRegisterOptimizerTestSingleTemporaryNotMaterializedForInputTest)
            },
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest {
    pub base: BytecodeRegisterOptimizerTest,
}

impl BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest {
    pub unsafe fn test_body(this: *mut Self) {
        BytecodeRegisterOptimizerTest::initialize(this as *mut BytecodeRegisterOptimizerTest, 3, 1);
        let parameter = Register::from_parameter_index(1);
        let temp0 = BytecodeRegisterOptimizerTest::new_temporary(this as *mut BytecodeRegisterOptimizerTest);
        let temp1 = BytecodeRegisterOptimizerTest::new_temporary(this as *mut BytecodeRegisterOptimizerTest);
        BytecodeRegisterOptimizer::prepare_for_bytecode::<
            { Bytecode::LdaSmi as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
        >(BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest));
        BytecodeRegisterOptimizer::do_star(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            temp0,
        );
        BytecodeRegisterOptimizer::do_mov(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            parameter,
            temp1,
        );
        let _cmp = cmp_eq_impl_usize(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"write_count() == 0u");
        BytecodeRegisterOptimizer::prepare_for_bytecode::<
            { Bytecode::CallJSRuntime as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
        >(BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest));
        let reg_list = BytecodeRegisterOptimizer::get_input_register_list(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            BytecodeUtils::new_register_list(temp0.index(), 2),
        );
        check_eq!(
            temp0.index(),
            reg_list.first_register().index(),
            c"temp0.index() == reg_list.first_register().index()"
        );
        check_eq!(2, reg_list.register_count(), c"2 == reg_list.register_count()");
        let _cmp = cmp_eq_impl_usize(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            2,
        );
        rt::check!(_cmp, v8_fatal, c"write_count() == 2u");
        let _cmp = cmp_eq_impl_bytecode(
            (*vector::<RegisterTransfer, allocator<RegisterTransfer>>::at(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0,
            ))
            .bytecode,
            Bytecode::Star,
        );
        rt::check!(_cmp, v8_fatal, c"output()->at(0).bytecode == Bytecode::kStar");
        check_eq!(
            (*vector::<RegisterTransfer, allocator<RegisterTransfer>>::at(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0
            ))
            .output
            .index(),
            temp0.index(),
            c"output()->at(0).output.index() == temp0.index()"
        );
        let _cmp = cmp_eq_impl_bytecode(
            (*vector::<RegisterTransfer, allocator<RegisterTransfer>>::at(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                1,
            ))
            .bytecode,
            Bytecode::Mov,
        );
        rt::check!(_cmp, v8_fatal, c"output()->at(1).bytecode == Bytecode::kMov");
        check_eq!(
            (*vector::<RegisterTransfer, allocator<RegisterTransfer>>::at(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                1
            ))
            .input
            .index(),
            parameter.index(),
            c"output()->at(1).input.index() == parameter.index()"
        );
        check_eq!(
            (*vector::<RegisterTransfer, allocator<RegisterTransfer>>::at(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                1
            ))
            .output
            .index(),
            temp1.index(),
            c"output()->at(1).output.index() == temp1.index()"
        );
    }
}

pub static BYTECODE_REGISTER_OPTIMIZER_TEST_RANGE_OF_TEMPORARIES_MATERIALIZED_FOR_INPUT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_bytecode_register_optimizer_test_range_of_temporaries_materialized_for_input_test_test_info() {
    *BYTECODE_REGISTER_OPTIMIZER_TEST_RANGE_OF_TEMPORARIES_MATERIALIZED_FOR_INPUT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BytecodeRegisterOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RangeOfTemporariesMaterializedForInput".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 194)).0, get_type_id_bytecode_register_optimizer_test(), SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(), 194), SuiteApiResolver::<BytecodeRegisterOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(), 194), UniquePtrBytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest>, UniquePtrBytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest>(TestFactoryImpl::<BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest>::new_bytecode_register_optimizer_test_range_of_temporaries_materialized_for_input_test())).0) as *mut TestFactoryBase)
    };
}

impl BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeRegisterOptimizerTest::construct(this as *mut BytecodeRegisterOptimizerTest);
        (*this).base.base_bytecode_writer.vptr =
            rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_RANGE_OF_TEMPORARIES_MATERIALIZED_FOR_INPUT_TEST_VTABLE);
        (*this).base.base_with_zone_mixin.base.base.base.base.base.vptr =
            rt::table!(BYTECODE_REGISTER_OPTIMIZER_TEST_RANGE_OF_TEMPORARIES_MATERIALIZED_FOR_INPUT_TEST_VTABLE, 1);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeRegisterOptimizerTest::destroy(this as *mut BytecodeRegisterOptimizerTest);
    }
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
        type_info: std::ptr::null(),
        slots: BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTestVtable {
            destroy: BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest::destroy,
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            emit_ldar: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::emit_ldar(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            emit_star: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::emit_star(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            emit_mov: |p0, p1, p2| unsafe {
                BytecodeRegisterOptimizerTest::emit_mov(
                    p0 as *mut BytecodeRegisterOptimizerTest,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            test_body: BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest::test_body,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest,
            base.base_with_zone_mixin
        ) as isize),
        type_info: std::ptr::null(),
        slots: TestWithIsolateAndZoneVtable {
            destroy: |p0| unsafe {
                BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest,
                        base.base_with_zone_mixin
                    ),
                )
                    as *mut BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest)
            },
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest,
                        base.base_with_zone_mixin
                    ),
                )
                    as *mut BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest,
                    base.base_with_zone_mixin
                )) as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| unsafe {
                BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest::test_body((p0 as *mut u8).sub(
                    offset_of!(
                        BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest,
                        base.base_with_zone_mixin
                    ),
                )
                    as *mut BytecodeRegisterOptimizerTestRangeOfTemporariesMaterializedForInputTest)
            },
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
));
