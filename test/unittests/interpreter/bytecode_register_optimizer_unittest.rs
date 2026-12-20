// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-register-optimizer-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_99a6_599a6, make_unique_T_712, unique_ptr_4615, unique_ptr_6c40, unique_ptr_7ed4, unique_ptr_a738,
    unique_ptr_ce7c, unique_ptr_d406, unique_ptr_d96c,
};
use crate::lib::__vector::vector::vector_RegisterTransfer;
use crate::lib::string::basic_string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_3247d, base_CmpEQImpl_T_T_424_52daf};
use crate::src::copies::base::logging::CmpEQImpl_usize_u32;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecode_register_allocator::BytecodeRegisterAllocator;
use crate::src::interpreter::bytecode_register_optimizer::{
    BytecodeRegisterOptimizer, BytecodeRegisterOptimizer_BytecodeWriter,
};
use crate::src::interpreter::bytecodes::{Bytecode, bytecode};
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_BytecodeRegisterOptimizerTest;
use crate::test_::unittests::interpreter::bytecode_utils::BytecodeUtils;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithInternalIsolateMixin, WithZoneMixin, WithZoneMixin_vtable};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestInfo};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTest {
    pub base_BytecodeWriter: BytecodeRegisterOptimizer_BytecodeWriter,
    pub base_TestWithIsolateAndZone: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
    pub register_allocator_: *mut BytecodeRegisterAllocator,
    pub register_optimizer_: *mut BytecodeRegisterOptimizer,
    pub output_: vector_RegisterTransfer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTest_vtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterOptimizerTest),
    pub delete: unsafe fn(*mut BytecodeRegisterOptimizerTest),
    pub EmitLdar: unsafe fn(*mut BytecodeRegisterOptimizerTest, u32),
    pub EmitStar: unsafe fn(*mut BytecodeRegisterOptimizerTest, u32),
    pub EmitMov: unsafe fn(*mut BytecodeRegisterOptimizerTest, u32, u32),
}

pub static BytecodeRegisterOptimizerTest_VTABLE: rt::Const<(
    rt::VTable<BytecodeRegisterOptimizerTest_vtable>,
    rt::VTable<WithZoneMixin_vtable<WithInternalIsolateMixin<TestWithIsolate>>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeRegisterOptimizerTest_vtable {
            destroy: BytecodeRegisterOptimizerTest::dtor,
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            EmitLdar: |p0, p1| unsafe { BytecodeRegisterOptimizerTest::EmitLdar(p0, rt::same_bytes(p1)) },
            EmitStar: |p0, p1| unsafe { BytecodeRegisterOptimizerTest::EmitStar(p0, rt::same_bytes(p1)) },
            EmitMov: |p0, p1, p2| unsafe {
                BytecodeRegisterOptimizerTest::EmitMov(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(BytecodeRegisterOptimizerTest, base_TestWithIsolateAndZone) as isize),
        type_info: std::ptr::null(),
        slots: WithZoneMixin_vtable::<WithInternalIsolateMixin<TestWithIsolate>> {
            destroy: |p0| unsafe {
                BytecodeRegisterOptimizerTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(BytecodeRegisterOptimizerTest, base_TestWithIsolateAndZone))
                        as *mut BytecodeRegisterOptimizerTest,
                )
            },
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(BytecodeRegisterOptimizerTest, base_TestWithIsolateAndZone))
                        as *mut BytecodeRegisterOptimizerTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(BytecodeRegisterOptimizerTest, base_TestWithIsolateAndZone))
                        as *mut rt::c_void,
                );
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTest_RegisterTransfer {
    pub bytecode: Bytecode,
    pub input: Register,
    pub output: Register,
}

impl BytecodeRegisterOptimizerTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut BytecodeRegisterOptimizer_BytecodeWriter) = BytecodeRegisterOptimizer_BytecodeWriter::new();
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            &raw mut (*this).base_TestWithIsolateAndZone,
        );
        (*this).base_BytecodeWriter.vptr =
            &raw const BytecodeRegisterOptimizerTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_TestWithIsolateAndZone.base.base.base.base.base.vptr =
            &raw const BytecodeRegisterOptimizerTest_VTABLE.0.1.slots as *const rt::Table;
        (*this).output_ = vector_RegisterTransfer::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base_BytecodeWriter.vptr =
            &raw const BytecodeRegisterOptimizerTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_TestWithIsolateAndZone.base.base.base.base.base.vptr =
            &raw const BytecodeRegisterOptimizerTest_VTABLE.0.1.slots as *const rt::Table;
        if !(*this).register_allocator_.is_null() {
            rt::operator_delete((*this).register_allocator_ as *mut rt::c_void);
        }
        vector_RegisterTransfer::__Cr_dtor_6810b(&raw mut (*this).output_);
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            &raw mut (*this).base_TestWithIsolateAndZone,
        );
        BytecodeRegisterOptimizer_BytecodeWriter::dtor(this as *mut BytecodeRegisterOptimizer_BytecodeWriter);
    }

    #[inline]
    pub unsafe fn Initialize(this: *mut Self, number_of_parameters: i32, number_of_locals: i32) {
        (*this).register_allocator_ = rt::new_at(
            rt::operator_new(size_of::<BytecodeRegisterAllocator>()) as *mut BytecodeRegisterAllocator,
            BytecodeRegisterAllocator::new(number_of_locals),
        );
        (*this).register_optimizer_ = Zone::New_BytecodeRegisterOptimizer(
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                &raw mut (*this).base_TestWithIsolateAndZone,
            ),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                &raw mut (*this).base_TestWithIsolateAndZone,
            ),
            (*this).register_allocator_,
            number_of_locals,
            number_of_parameters,
            this as *mut BytecodeRegisterOptimizer_BytecodeWriter,
        );
    }

    #[inline]
    pub unsafe fn EmitLdar(this: *mut Self, input: Register) {
        vector_RegisterTransfer::__Cr_push_back_T_780bf(
            &raw mut (*this).output_,
            BytecodeRegisterOptimizerTest_RegisterTransfer {
                bytecode: bytecode::kLdar,
                input,
                output: Register::new(Register::kInvalidIndex),
            },
        );
    }

    #[inline]
    pub unsafe fn EmitStar(this: *mut Self, output: Register) {
        vector_RegisterTransfer::__Cr_push_back_T_780bf(
            &raw mut (*this).output_,
            BytecodeRegisterOptimizerTest_RegisterTransfer {
                bytecode: bytecode::kStar,
                input: Register::new(Register::kInvalidIndex),
                output,
            },
        );
    }

    #[inline]
    pub unsafe fn EmitMov(this: *mut Self, input: Register, output: Register) {
        vector_RegisterTransfer::__Cr_push_back_T_780bf(
            &raw mut (*this).output_,
            BytecodeRegisterOptimizerTest_RegisterTransfer { bytecode: bytecode::kMov, input, output },
        );
    }

    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut BytecodeRegisterAllocator { (*this).register_allocator_ }

    #[inline]
    pub unsafe fn optimizer(this: *mut Self) -> *mut BytecodeRegisterOptimizer { (*this).register_optimizer_ }

    #[inline]
    pub unsafe fn NewTemporary(this: *mut Self) -> Register {
        BytecodeRegisterAllocator::NewRegister(Self::allocator(this))
    }

    #[inline]
    pub unsafe fn ReleaseTemporaries(this: *mut Self, reg: Register) {
        BytecodeRegisterAllocator::ReleaseRegisters(Self::allocator(this), reg.index());
    }

    #[inline]
    pub unsafe fn write_count(this: *const Self) -> usize { vector_RegisterTransfer::size(&raw const (*this).output_) }

    #[inline]
    pub unsafe fn output(this: *mut Self) -> *const vector_RegisterTransfer { &raw const (*this).output_ }
}

// Sanity tests.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test {
    pub base: BytecodeRegisterOptimizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test),
    pub delete: unsafe fn(*mut BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test),
    pub EmitLdar: unsafe fn(*mut BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test, u32),
    pub EmitStar: unsafe fn(*mut BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test, u32),
    pub EmitMov: unsafe fn(*mut BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test, u32, u32),
    pub TestBody: unsafe fn(*mut BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test),
}

pub static BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test_vtable>,
    rt::VTable<WithZoneMixin_vtable<WithInternalIsolateMixin<TestWithIsolate>>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test_vtable {
            destroy: BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test::dtor,
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            EmitLdar: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::EmitLdar(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            EmitStar: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::EmitStar(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            EmitMov: |p0, p1, p2| unsafe {
                BytecodeRegisterOptimizerTest::EmitMov(
                    p0 as *mut BytecodeRegisterOptimizerTest,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            TestBody: BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test::TestBody,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test,
            base.base_TestWithIsolateAndZone
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithZoneMixin_vtable::<WithInternalIsolateMixin<TestWithIsolate>> {
            destroy: |p0| unsafe {
                BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test,
                    base.base_TestWithIsolateAndZone
                ))
                    as *mut BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test)
            },
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test,
                    base.base_TestWithIsolateAndZone
                ))
                    as *mut BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test,
                    base.base_TestWithIsolateAndZone
                )) as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| unsafe {
                BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test::TestBody((p0 as *mut u8).sub(
                    offset_of!(
                        BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test,
                        base.base_TestWithIsolateAndZone
                    ),
                )
                    as *mut BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test)
            },
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
));

impl BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeRegisterOptimizerTest::ctor(this as *mut BytecodeRegisterOptimizerTest);
        (*this).base.base_BytecodeWriter.vptr =
            &raw const BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base_TestWithIsolateAndZone.base.base.base.base.base.vptr =
            &raw const BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test_VTABLE.0.1.slots
                as *const rt::Table;
        // Sanity tests.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        BytecodeRegisterOptimizerTest::Initialize(this as *mut BytecodeRegisterOptimizerTest, 1, 1);
        let temp = BytecodeRegisterOptimizerTest::NewTemporary(this as *mut BytecodeRegisterOptimizerTest);
        BytecodeRegisterOptimizer::DoStar(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            temp,
        );
        let _cmp = CmpEQImpl_usize_u32(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"write_count() == 0u");
        BytecodeRegisterOptimizer::Flush(BytecodeRegisterOptimizerTest::optimizer(
            this as *mut BytecodeRegisterOptimizerTest,
        ));
        let _cmp = CmpEQImpl_usize_u32(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"write_count() == 1u");
        let _cmp = base_CmpEQImpl_T_T_424_3247d(
            (*vector_RegisterTransfer::__Cr_at_usize_const_2bde3(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0,
            ))
            .bytecode,
            bytecode::kStar,
        );
        rt::check!(_cmp, V8_Fatal, c"output()->at(0).bytecode == Bytecode::kStar");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*vector_RegisterTransfer::__Cr_at_usize_const_2bde3(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0,
            ))
            .output
            .index(),
            temp.index(),
        );
        rt::check!(_cmp, V8_Fatal, c"output()->at(0).output.index() == temp.index()");
    }
}

pub static BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test_test_info_() {
    *BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_99a6_599a6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeRegisterOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TemporaryMaterializedForFlush".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    68,
                );
                t_2.live()
            },
            GetTypeId_BytecodeRegisterOptimizerTest(),
            SuiteApiResolver::<BytecodeRegisterOptimizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                68,
            ),
            SuiteApiResolver::<BytecodeRegisterOptimizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                68,
            ),
            __Cr_unique_ptr_99a6_599a6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test>,
                >(TestFactoryImpl::<
                    BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test,
                >::internal_new_51491());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeRegisterOptimizerTest_TemporaryMaterializedForFlush_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeRegisterOptimizerTest::dtor(this as *mut BytecodeRegisterOptimizerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test {
    pub base: BytecodeRegisterOptimizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test),
    pub delete: unsafe fn(*mut BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test),
    pub EmitLdar: unsafe fn(*mut BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test, u32),
    pub EmitStar: unsafe fn(*mut BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test, u32),
    pub EmitMov: unsafe fn(*mut BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test, u32, u32),
    pub TestBody: unsafe fn(*mut BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test),
}

pub static BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test_vtable>,
    rt::VTable<WithZoneMixin_vtable<WithInternalIsolateMixin<TestWithIsolate>>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test_vtable {
            destroy: BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test::dtor,
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            EmitLdar: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::EmitLdar(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            EmitStar: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::EmitStar(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            EmitMov: |p0, p1, p2| unsafe {
                BytecodeRegisterOptimizerTest::EmitMov(
                    p0 as *mut BytecodeRegisterOptimizerTest,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            TestBody: BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test::TestBody,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test,
            base.base_TestWithIsolateAndZone
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithZoneMixin_vtable::<WithInternalIsolateMixin<TestWithIsolate>> {
            destroy: |p0| unsafe {
                BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test,
                    base.base_TestWithIsolateAndZone
                ))
                    as *mut BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test)
            },
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test,
                    base.base_TestWithIsolateAndZone
                ))
                    as *mut BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test,
                    base.base_TestWithIsolateAndZone
                )) as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| unsafe {
                BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test::TestBody((p0 as *mut u8).sub(
                    offset_of!(
                        BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test,
                        base.base_TestWithIsolateAndZone
                    ),
                )
                    as *mut BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test)
            },
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
));

impl BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeRegisterOptimizerTest::ctor(this as *mut BytecodeRegisterOptimizerTest);
        (*this).base.base_BytecodeWriter.vptr =
            &raw const BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base_TestWithIsolateAndZone.base.base.base.base.base.vptr =
            &raw const BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test_VTABLE.0.1.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        BytecodeRegisterOptimizerTest::Initialize(this as *mut BytecodeRegisterOptimizerTest, 1, 1);
        let temp = BytecodeRegisterOptimizerTest::NewTemporary(this as *mut BytecodeRegisterOptimizerTest);
        BytecodeRegisterOptimizer::DoStar(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            temp,
        );
        let _cmp = CmpEQImpl_usize_u32(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"write_count() == 0u");
        BytecodeRegisterOptimizer::PrepareForBytecode::<154, 0>(BytecodeRegisterOptimizerTest::optimizer(
            this as *mut BytecodeRegisterOptimizerTest,
        ));
        let _cmp = CmpEQImpl_usize_u32(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"write_count() == 1u");
        let _cmp = base_CmpEQImpl_T_T_424_3247d(
            (*vector_RegisterTransfer::__Cr_at_usize_const_2bde3(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0,
            ))
            .bytecode,
            bytecode::kStar,
        );
        rt::check!(_cmp, V8_Fatal, c"output()->at(0).bytecode == Bytecode::kStar");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*vector_RegisterTransfer::__Cr_at_usize_const_2bde3(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0,
            ))
            .output
            .index(),
            temp.index(),
        );
        rt::check!(_cmp, V8_Fatal, c"output()->at(0).output.index() == temp.index()");
    }
}

pub static BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test_test_info_() {
    *BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d96c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeRegisterOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TemporaryMaterializedForJump".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    79,
                );
                t_2.live()
            },
            GetTypeId_BytecodeRegisterOptimizerTest(),
            SuiteApiResolver::<BytecodeRegisterOptimizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                79,
            ),
            SuiteApiResolver::<BytecodeRegisterOptimizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                79,
            ),
            unique_ptr_d96c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test>,
                >(TestFactoryImpl::<
                    BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test,
                >::internal_new_00ddd());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeRegisterOptimizerTest_TemporaryMaterializedForJump_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeRegisterOptimizerTest::dtor(this as *mut BytecodeRegisterOptimizerTest);
    }
}

// Basic Register Optimizations

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test {
    pub base: BytecodeRegisterOptimizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test),
    pub delete: unsafe fn(*mut BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test),
    pub EmitLdar: unsafe fn(*mut BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test, u32),
    pub EmitStar: unsafe fn(*mut BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test, u32),
    pub EmitMov: unsafe fn(*mut BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test, u32, u32),
    pub TestBody: unsafe fn(*mut BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test),
}

pub static BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test_vtable>,
    rt::VTable<WithZoneMixin_vtable<WithInternalIsolateMixin<TestWithIsolate>>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test_vtable {
            destroy: BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test::dtor,
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            EmitLdar: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::EmitLdar(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            EmitStar: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::EmitStar(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            EmitMov: |p0, p1, p2| unsafe {
                BytecodeRegisterOptimizerTest::EmitMov(
                    p0 as *mut BytecodeRegisterOptimizerTest,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            TestBody: BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test::TestBody,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test,
            base.base_TestWithIsolateAndZone
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithZoneMixin_vtable::<WithInternalIsolateMixin<TestWithIsolate>> {
            destroy: |p0| unsafe {
                BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test,
                    base.base_TestWithIsolateAndZone
                ))
                    as *mut BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test)
            },
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test,
                    base.base_TestWithIsolateAndZone
                ))
                    as *mut BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test,
                    base.base_TestWithIsolateAndZone
                )) as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| unsafe {
                BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test::TestBody((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test,
                    base.base_TestWithIsolateAndZone
                ))
                    as *mut BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test)
            },
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
));

impl BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeRegisterOptimizerTest::ctor(this as *mut BytecodeRegisterOptimizerTest);
        (*this).base.base_BytecodeWriter.vptr =
            &raw const BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_TestWithIsolateAndZone.base.base.base.base.base.vptr =
            &raw const BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test_VTABLE.0.1.slots as *const rt::Table;
        // Basic Register Optimizations
    }

    pub unsafe fn TestBody(this: *mut Self) {
        BytecodeRegisterOptimizerTest::Initialize(this as *mut BytecodeRegisterOptimizerTest, 3, 1);
        let parameter = Register::FromParameterIndex(1);
        BytecodeRegisterOptimizer::DoLdar(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            parameter,
        );
        let _cmp = CmpEQImpl_usize_u32(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"write_count() == 0u");
        let temp = BytecodeRegisterOptimizerTest::NewTemporary(this as *mut BytecodeRegisterOptimizerTest);
        BytecodeRegisterOptimizer::DoStar(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            temp,
        );
        BytecodeRegisterOptimizerTest::ReleaseTemporaries(this as *mut BytecodeRegisterOptimizerTest, temp);
        let _cmp = CmpEQImpl_usize_u32(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"write_count() == 0u");
        BytecodeRegisterOptimizer::PrepareForBytecode::<187, 1>(BytecodeRegisterOptimizerTest::optimizer(
            this as *mut BytecodeRegisterOptimizerTest,
        ));
        let _cmp = base_CmpEQImpl_T_T_424_3247d(
            (*vector_RegisterTransfer::__Cr_at_usize_const_2bde3(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0,
            ))
            .bytecode,
            bytecode::kLdar,
        );
        rt::check!(_cmp, V8_Fatal, c"output()->at(0).bytecode == Bytecode::kLdar");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*vector_RegisterTransfer::__Cr_at_usize_const_2bde3(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0,
            ))
            .input
            .index(),
            parameter.index(),
        );
        rt::check!(_cmp, V8_Fatal, c"output()->at(0).input.index() == parameter.index()");
    }
}

pub static BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test_test_info_() {
    *BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4615);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeRegisterOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TemporaryNotEmitted".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    93,
                );
                t_2.live()
            },
            GetTypeId_BytecodeRegisterOptimizerTest(),
            SuiteApiResolver::<BytecodeRegisterOptimizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                93,
            ),
            SuiteApiResolver::<BytecodeRegisterOptimizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                93,
            ),
            unique_ptr_4615::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test>>(TestFactoryImpl::<BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test>::internal_new_9533f7c2ba4e3dfb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeRegisterOptimizerTest_TemporaryNotEmitted_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeRegisterOptimizerTest::dtor(this as *mut BytecodeRegisterOptimizerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test {
    pub base: BytecodeRegisterOptimizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test),
    pub delete: unsafe fn(*mut BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test),
    pub EmitLdar: unsafe fn(*mut BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test, u32),
    pub EmitStar: unsafe fn(*mut BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test, u32),
    pub EmitMov: unsafe fn(*mut BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test, u32, u32),
    pub TestBody: unsafe fn(*mut BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test),
}

pub static BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test_vtable>,
    rt::VTable<WithZoneMixin_vtable<WithInternalIsolateMixin<TestWithIsolate>>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test_vtable {
            destroy: BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test::dtor,
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            EmitLdar: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::EmitLdar(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            EmitStar: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::EmitStar(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            EmitMov: |p0, p1, p2| unsafe {
                BytecodeRegisterOptimizerTest::EmitMov(
                    p0 as *mut BytecodeRegisterOptimizerTest,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            TestBody: BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test::TestBody,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test,
            base.base_TestWithIsolateAndZone
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithZoneMixin_vtable::<WithInternalIsolateMixin<TestWithIsolate>> {
            destroy: |p0| unsafe {
                BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test,
                    base.base_TestWithIsolateAndZone
                ))
                    as *mut BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test)
            },
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test,
                    base.base_TestWithIsolateAndZone
                ))
                    as *mut BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test,
                    base.base_TestWithIsolateAndZone
                )) as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| unsafe {
                BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test::TestBody((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test,
                    base.base_TestWithIsolateAndZone
                ))
                    as *mut BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test)
            },
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
));

impl BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeRegisterOptimizerTest::ctor(this as *mut BytecodeRegisterOptimizerTest);
        (*this).base.base_BytecodeWriter.vptr =
            &raw const BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_TestWithIsolateAndZone.base.base.base.base.base.vptr =
            &raw const BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        BytecodeRegisterOptimizerTest::Initialize(this as *mut BytecodeRegisterOptimizerTest, 3, 1);
        BytecodeRegisterOptimizer::PrepareForBytecode::<13, 2>(BytecodeRegisterOptimizerTest::optimizer(
            this as *mut BytecodeRegisterOptimizerTest,
        ));
        let temp0 = BytecodeRegisterOptimizerTest::NewTemporary(this as *mut BytecodeRegisterOptimizerTest);
        let temp1 = BytecodeRegisterOptimizerTest::NewTemporary(this as *mut BytecodeRegisterOptimizerTest);
        BytecodeRegisterOptimizer::DoStar(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            temp1,
        );
        let _cmp = CmpEQImpl_usize_u32(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"write_count() == 0u");
        BytecodeRegisterOptimizer::PrepareForBytecode::<13, 2>(BytecodeRegisterOptimizerTest::optimizer(
            this as *mut BytecodeRegisterOptimizerTest,
        ));
        let _cmp = CmpEQImpl_usize_u32(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"write_count() == 1u");
        let _cmp = base_CmpEQImpl_T_T_424_3247d(
            (*vector_RegisterTransfer::__Cr_at_usize_const_2bde3(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0,
            ))
            .bytecode,
            bytecode::kStar,
        );
        rt::check!(_cmp, V8_Fatal, c"output()->at(0).bytecode == Bytecode::kStar");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*vector_RegisterTransfer::__Cr_at_usize_const_2bde3(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0,
            ))
            .output
            .index(),
            temp1.index(),
        );
        rt::check!(_cmp, V8_Fatal, c"output()->at(0).output.index() == temp1.index()");
        BytecodeRegisterOptimizer::DoMov(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            temp1,
            temp0,
        );
        let _cmp = CmpEQImpl_usize_u32(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"write_count() == 1u");
        BytecodeRegisterOptimizerTest::ReleaseTemporaries(this as *mut BytecodeRegisterOptimizerTest, temp1);
        let _cmp = CmpEQImpl_usize_u32(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"write_count() == 1u");
        BytecodeRegisterOptimizer::DoLdar(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            temp0,
        );
        let _cmp = CmpEQImpl_usize_u32(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"write_count() == 1u");
        BytecodeRegisterOptimizer::PrepareForBytecode::<187, 1>(BytecodeRegisterOptimizerTest::optimizer(
            this as *mut BytecodeRegisterOptimizerTest,
        ));
        let _cmp = CmpEQImpl_usize_u32(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            2,
        );
        rt::check!(_cmp, V8_Fatal, c"write_count() == 2u");
        let _cmp = base_CmpEQImpl_T_T_424_3247d(
            (*vector_RegisterTransfer::__Cr_at_usize_const_2bde3(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                1,
            ))
            .bytecode,
            bytecode::kLdar,
        );
        rt::check!(_cmp, V8_Fatal, c"output()->at(1).bytecode == Bytecode::kLdar");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*vector_RegisterTransfer::__Cr_at_usize_const_2bde3(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                1,
            ))
            .input
            .index(),
            temp1.index(),
        );
        rt::check!(_cmp, V8_Fatal, c"output()->at(1).input.index() == temp1.index()");
    }
}

pub static BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test_test_info_() {
    *BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6c40);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeRegisterOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReleasedRegisterUsed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    109,
                );
                t_2.live()
            },
            GetTypeId_BytecodeRegisterOptimizerTest(),
            SuiteApiResolver::<BytecodeRegisterOptimizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver::<BytecodeRegisterOptimizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                109,
            ),
            unique_ptr_6c40::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test>>(
                    TestFactoryImpl::<BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test>::internal_new_7daf9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeRegisterOptimizerTest_ReleasedRegisterUsed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeRegisterOptimizerTest::dtor(this as *mut BytecodeRegisterOptimizerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test {
    pub base: BytecodeRegisterOptimizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test),
    pub delete: unsafe fn(*mut BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test),
    pub EmitLdar: unsafe fn(*mut BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test, u32),
    pub EmitStar: unsafe fn(*mut BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test, u32),
    pub EmitMov: unsafe fn(*mut BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test, u32, u32),
    pub TestBody: unsafe fn(*mut BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test),
}

pub static BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test_vtable>,
    rt::VTable<WithZoneMixin_vtable<WithInternalIsolateMixin<TestWithIsolate>>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test_vtable {
            destroy: BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test::dtor,
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            EmitLdar: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::EmitLdar(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            EmitStar: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::EmitStar(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            EmitMov: |p0, p1, p2| unsafe {
                BytecodeRegisterOptimizerTest::EmitMov(
                    p0 as *mut BytecodeRegisterOptimizerTest,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            TestBody: BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test::TestBody,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test,
            base.base_TestWithIsolateAndZone
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithZoneMixin_vtable::<WithInternalIsolateMixin<TestWithIsolate>> {
            destroy: |p0| unsafe {
                BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test,
                    base.base_TestWithIsolateAndZone
                ))
                    as *mut BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test)
            },
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test,
                    base.base_TestWithIsolateAndZone
                ))
                    as *mut BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test,
                    base.base_TestWithIsolateAndZone
                )) as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| unsafe {
                BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test::TestBody((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test,
                    base.base_TestWithIsolateAndZone
                ))
                    as *mut BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test)
            },
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
));

impl BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeRegisterOptimizerTest::ctor(this as *mut BytecodeRegisterOptimizerTest);
        (*this).base.base_BytecodeWriter.vptr =
            &raw const BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base_TestWithIsolateAndZone.base.base.base.base.base.vptr =
            &raw const BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test_VTABLE.0.1.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        BytecodeRegisterOptimizerTest::Initialize(this as *mut BytecodeRegisterOptimizerTest, 3, 1);
        BytecodeRegisterOptimizer::PrepareForBytecode::<13, 2>(BytecodeRegisterOptimizerTest::optimizer(
            this as *mut BytecodeRegisterOptimizerTest,
        ));
        let temp0 = BytecodeRegisterOptimizerTest::NewTemporary(this as *mut BytecodeRegisterOptimizerTest);
        let temp1 = BytecodeRegisterOptimizerTest::NewTemporary(this as *mut BytecodeRegisterOptimizerTest);
        BytecodeRegisterOptimizer::DoStar(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            temp0,
        );
        let _cmp = CmpEQImpl_usize_u32(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"write_count() == 0u");
        BytecodeRegisterOptimizer::DoStar(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            temp1,
        );
        let _cmp = CmpEQImpl_usize_u32(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"write_count() == 0u");
        BytecodeRegisterOptimizerTest::ReleaseTemporaries(this as *mut BytecodeRegisterOptimizerTest, temp1);
        BytecodeRegisterOptimizer::Flush(BytecodeRegisterOptimizerTest::optimizer(
            this as *mut BytecodeRegisterOptimizerTest,
        ));
        let _cmp = CmpEQImpl_usize_u32(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"write_count() == 1u");
        let _cmp = base_CmpEQImpl_T_T_424_3247d(
            (*vector_RegisterTransfer::__Cr_at_usize_const_2bde3(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0,
            ))
            .bytecode,
            bytecode::kStar,
        );
        rt::check!(_cmp, V8_Fatal, c"output()->at(0).bytecode == Bytecode::kStar");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*vector_RegisterTransfer::__Cr_at_usize_const_2bde3(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0,
            ))
            .output
            .index(),
            temp0.index(),
        );
        rt::check!(_cmp, V8_Fatal, c"output()->at(0).output.index() == temp0.index()");
    }
}

pub static BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test_test_info_() {
    *BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ce7c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeRegisterOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReleasedRegisterNotFlushed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    138,
                );
                t_2.live()
            },
            GetTypeId_BytecodeRegisterOptimizerTest(),
            SuiteApiResolver::<BytecodeRegisterOptimizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                138,
            ),
            SuiteApiResolver::<BytecodeRegisterOptimizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                138,
            ),
            unique_ptr_ce7c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test>,
                >(TestFactoryImpl::<
                    BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test,
                >::internal_new_88aea());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeRegisterOptimizerTest_ReleasedRegisterNotFlushed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeRegisterOptimizerTest::dtor(this as *mut BytecodeRegisterOptimizerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test {
    pub base: BytecodeRegisterOptimizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test),
    pub delete: unsafe fn(*mut BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test),
    pub EmitLdar: unsafe fn(*mut BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test, u32),
    pub EmitStar: unsafe fn(*mut BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test, u32),
    pub EmitMov: unsafe fn(*mut BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test, u32, u32),
    pub TestBody: unsafe fn(*mut BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test),
}

pub static BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test_vtable>,
    rt::VTable<WithZoneMixin_vtable<WithInternalIsolateMixin<TestWithIsolate>>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test_vtable {
            destroy: BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test::dtor,
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            EmitLdar: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::EmitLdar(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            EmitStar: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::EmitStar(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            EmitMov: |p0, p1, p2| unsafe {
                BytecodeRegisterOptimizerTest::EmitMov(
                    p0 as *mut BytecodeRegisterOptimizerTest,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            TestBody: BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test::TestBody,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test,
            base.base_TestWithIsolateAndZone
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithZoneMixin_vtable::<WithInternalIsolateMixin<TestWithIsolate>> {
            destroy: |p0| unsafe {
                BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test,
                    base.base_TestWithIsolateAndZone
                ))
                    as *mut BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test)
            },
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test,
                    base.base_TestWithIsolateAndZone
                ))
                    as *mut BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test,
                    base.base_TestWithIsolateAndZone
                )) as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| unsafe {
                BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test::TestBody((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test,
                    base.base_TestWithIsolateAndZone
                ))
                    as *mut BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test)
            },
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
));

impl BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeRegisterOptimizerTest::ctor(this as *mut BytecodeRegisterOptimizerTest);
        (*this).base.base_BytecodeWriter.vptr =
            &raw const BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_TestWithIsolateAndZone.base.base.base.base.base.vptr =
            &raw const BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        BytecodeRegisterOptimizerTest::Initialize(this as *mut BytecodeRegisterOptimizerTest, 3, 1);
        let parameter = Register::FromParameterIndex(1);
        BytecodeRegisterOptimizer::DoLdar(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            parameter,
        );
        let _cmp = CmpEQImpl_usize_u32(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"write_count() == 0u");
        let local = Register::new(0);
        BytecodeRegisterOptimizer::DoStar(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            local,
        );
        let _cmp = CmpEQImpl_usize_u32(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"write_count() == 1u");
        let _cmp = base_CmpEQImpl_T_T_424_3247d(
            (*vector_RegisterTransfer::__Cr_at_usize_const_2bde3(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0,
            ))
            .bytecode,
            bytecode::kMov,
        );
        rt::check!(_cmp, V8_Fatal, c"output()->at(0).bytecode == Bytecode::kMov");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*vector_RegisterTransfer::__Cr_at_usize_const_2bde3(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0,
            ))
            .input
            .index(),
            parameter.index(),
        );
        rt::check!(_cmp, V8_Fatal, c"output()->at(0).input.index() == parameter.index()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*vector_RegisterTransfer::__Cr_at_usize_const_2bde3(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0,
            ))
            .output
            .index(),
            local.index(),
        );
        rt::check!(_cmp, V8_Fatal, c"output()->at(0).output.index() == local.index()");
        BytecodeRegisterOptimizer::PrepareForBytecode::<187, 1>(BytecodeRegisterOptimizerTest::optimizer(
            this as *mut BytecodeRegisterOptimizerTest,
        ));
        let _cmp = CmpEQImpl_usize_u32(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            2,
        );
        rt::check!(_cmp, V8_Fatal, c"write_count() == 2u");
        let _cmp = base_CmpEQImpl_T_T_424_3247d(
            (*vector_RegisterTransfer::__Cr_at_usize_const_2bde3(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                1,
            ))
            .bytecode,
            bytecode::kLdar,
        );
        rt::check!(_cmp, V8_Fatal, c"output()->at(1).bytecode == Bytecode::kLdar");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*vector_RegisterTransfer::__Cr_at_usize_const_2bde3(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                1,
            ))
            .input
            .index(),
            local.index(),
        );
        rt::check!(_cmp, V8_Fatal, c"output()->at(1).input.index() == local.index()");
    }
}

pub static BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test_test_info_() {
    *BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d406);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeRegisterOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StoresToLocalsImmediate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    156,
                );
                t_2.live()
            },
            GetTypeId_BytecodeRegisterOptimizerTest(),
            SuiteApiResolver::<BytecodeRegisterOptimizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                156,
            ),
            SuiteApiResolver::<BytecodeRegisterOptimizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                156,
            ),
            unique_ptr_d406::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test>,
                >(TestFactoryImpl::<
                    BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test,
                >::internal_new_40cda());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeRegisterOptimizerTest_StoresToLocalsImmediate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeRegisterOptimizerTest::dtor(this as *mut BytecodeRegisterOptimizerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test {
    pub base: BytecodeRegisterOptimizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test),
    pub delete: unsafe fn(*mut BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test),
    pub EmitLdar: unsafe fn(*mut BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test, u32),
    pub EmitStar: unsafe fn(*mut BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test, u32),
    pub EmitMov: unsafe fn(*mut BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test, u32, u32),
    pub TestBody: unsafe fn(*mut BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test),
}

pub static BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test_vtable>,
    rt::VTable<WithZoneMixin_vtable<WithInternalIsolateMixin<TestWithIsolate>>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test_vtable {
            destroy: BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test::dtor,
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            EmitLdar: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::EmitLdar(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            EmitStar: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::EmitStar(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            EmitMov: |p0, p1, p2| unsafe {
                BytecodeRegisterOptimizerTest::EmitMov(
                    p0 as *mut BytecodeRegisterOptimizerTest,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            TestBody: BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test::TestBody,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test,
            base.base_TestWithIsolateAndZone
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithZoneMixin_vtable::<WithInternalIsolateMixin<TestWithIsolate>> {
            destroy: |p0| unsafe {
                BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test::dtor((p0 as *mut u8).sub(
                    offset_of!(
                        BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test,
                        base.base_TestWithIsolateAndZone
                    ),
                )
                    as *mut BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test)
            },
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test::dtor((p0 as *mut u8).sub(
                    offset_of!(
                        BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test,
                        base.base_TestWithIsolateAndZone
                    ),
                )
                    as *mut BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test,
                    base.base_TestWithIsolateAndZone
                )) as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| unsafe {
                BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test::TestBody(
                    (p0 as *mut u8).sub(offset_of!(
                        BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test,
                        base.base_TestWithIsolateAndZone
                    ))
                        as *mut BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test,
                )
            },
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
));

impl BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeRegisterOptimizerTest::ctor(this as *mut BytecodeRegisterOptimizerTest);
        (*this).base.base_BytecodeWriter.vptr =
            &raw const BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base_TestWithIsolateAndZone.base.base.base.base.base.vptr =
            &raw const BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test_VTABLE.0.1.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        BytecodeRegisterOptimizerTest::Initialize(this as *mut BytecodeRegisterOptimizerTest, 3, 1);
        let parameter = Register::FromParameterIndex(1);
        let temp0 = BytecodeRegisterOptimizerTest::NewTemporary(this as *mut BytecodeRegisterOptimizerTest);
        let temp1 = BytecodeRegisterOptimizerTest::NewTemporary(this as *mut BytecodeRegisterOptimizerTest);
        BytecodeRegisterOptimizer::DoMov(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            parameter,
            temp0,
        );
        BytecodeRegisterOptimizer::DoMov(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            parameter,
            temp1,
        );
        let _cmp = CmpEQImpl_usize_u32(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"write_count() == 0u");
        let reg = BytecodeRegisterOptimizer::GetInputRegister(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            temp0,
        );
        let reg_list = BytecodeRegisterOptimizer::GetInputRegisterList(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            BytecodeUtils::NewRegisterList(temp0.index(), 1),
        );
        let _cmp = CmpEQImpl_usize_u32(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"write_count() == 0u");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(parameter.index(), reg.index());
        rt::check!(_cmp, V8_Fatal, c"parameter.index() == reg.index()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(parameter.index(), reg_list.first_register().index());
        rt::check!(_cmp, V8_Fatal, c"parameter.index() == reg_list.first_register().index()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, reg_list.register_count());
        rt::check!(_cmp, V8_Fatal, c"1 == reg_list.register_count()");
    }
}

pub static BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test_test_info_() {
    *BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a738);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeRegisterOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleTemporaryNotMaterializedForInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    176,
                );
                t_2.live()
            },
            GetTypeId_BytecodeRegisterOptimizerTest(),
            SuiteApiResolver::<BytecodeRegisterOptimizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                176,
            ),
            SuiteApiResolver::<BytecodeRegisterOptimizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                176,
            ),
            unique_ptr_a738::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test>,
                >(TestFactoryImpl::<
                    BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test,
                >::internal_new_eaad2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeRegisterOptimizerTest_SingleTemporaryNotMaterializedForInput_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeRegisterOptimizerTest::dtor(this as *mut BytecodeRegisterOptimizerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test {
    pub base: BytecodeRegisterOptimizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test),
    pub delete: unsafe fn(*mut BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test),
    pub EmitLdar: unsafe fn(*mut BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test, u32),
    pub EmitStar: unsafe fn(*mut BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test, u32),
    pub EmitMov: unsafe fn(*mut BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test, u32, u32),
    pub TestBody: unsafe fn(*mut BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test),
}

pub static BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test_vtable>,
    rt::VTable<WithZoneMixin_vtable<WithInternalIsolateMixin<TestWithIsolate>>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test_vtable {
            destroy: BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test::dtor,
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            EmitLdar: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::EmitLdar(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            EmitStar: |p0, p1| unsafe {
                BytecodeRegisterOptimizerTest::EmitStar(p0 as *mut BytecodeRegisterOptimizerTest, rt::same_bytes(p1))
            },
            EmitMov: |p0, p1, p2| unsafe {
                BytecodeRegisterOptimizerTest::EmitMov(
                    p0 as *mut BytecodeRegisterOptimizerTest,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            TestBody: BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test::TestBody,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test,
            base.base_TestWithIsolateAndZone
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithZoneMixin_vtable::<WithInternalIsolateMixin<TestWithIsolate>> {
            destroy: |p0| unsafe {
                BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test::dtor((p0 as *mut u8).sub(
                    offset_of!(
                        BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test,
                        base.base_TestWithIsolateAndZone
                    ),
                )
                    as *mut BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test)
            },
            delete: |p0| unsafe {
                BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test::dtor((p0 as *mut u8).sub(
                    offset_of!(
                        BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test,
                        base.base_TestWithIsolateAndZone
                    ),
                )
                    as *mut BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test,
                    base.base_TestWithIsolateAndZone
                )) as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| unsafe {
                BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test::TestBody(
                    (p0 as *mut u8).sub(offset_of!(
                        BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test,
                        base.base_TestWithIsolateAndZone
                    ))
                        as *mut BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test,
                )
            },
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
));

impl BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeRegisterOptimizerTest::ctor(this as *mut BytecodeRegisterOptimizerTest);
        (*this).base.base_BytecodeWriter.vptr =
            &raw const BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base_TestWithIsolateAndZone.base.base.base.base.base.vptr =
            &raw const BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test_VTABLE.0.1.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        BytecodeRegisterOptimizerTest::Initialize(this as *mut BytecodeRegisterOptimizerTest, 3, 1);
        let parameter = Register::FromParameterIndex(1);
        let temp0 = BytecodeRegisterOptimizerTest::NewTemporary(this as *mut BytecodeRegisterOptimizerTest);
        let temp1 = BytecodeRegisterOptimizerTest::NewTemporary(this as *mut BytecodeRegisterOptimizerTest);
        BytecodeRegisterOptimizer::PrepareForBytecode::<13, 2>(BytecodeRegisterOptimizerTest::optimizer(
            this as *mut BytecodeRegisterOptimizerTest,
        ));
        BytecodeRegisterOptimizer::DoStar(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            temp0,
        );
        BytecodeRegisterOptimizer::DoMov(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            parameter,
            temp1,
        );
        let _cmp = CmpEQImpl_usize_u32(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"write_count() == 0u");
        BytecodeRegisterOptimizer::PrepareForBytecode::<116, 2>(BytecodeRegisterOptimizerTest::optimizer(
            this as *mut BytecodeRegisterOptimizerTest,
        ));
        let reg_list = BytecodeRegisterOptimizer::GetInputRegisterList(
            BytecodeRegisterOptimizerTest::optimizer(this as *mut BytecodeRegisterOptimizerTest),
            BytecodeUtils::NewRegisterList(temp0.index(), 2),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(temp0.index(), reg_list.first_register().index());
        rt::check!(_cmp, V8_Fatal, c"temp0.index() == reg_list.first_register().index()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, reg_list.register_count());
        rt::check!(_cmp, V8_Fatal, c"2 == reg_list.register_count()");
        let _cmp = CmpEQImpl_usize_u32(
            BytecodeRegisterOptimizerTest::write_count(this as *const BytecodeRegisterOptimizerTest),
            2,
        );
        rt::check!(_cmp, V8_Fatal, c"write_count() == 2u");
        let _cmp = base_CmpEQImpl_T_T_424_3247d(
            (*vector_RegisterTransfer::__Cr_at_usize_const_2bde3(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0,
            ))
            .bytecode,
            bytecode::kStar,
        );
        rt::check!(_cmp, V8_Fatal, c"output()->at(0).bytecode == Bytecode::kStar");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*vector_RegisterTransfer::__Cr_at_usize_const_2bde3(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                0,
            ))
            .output
            .index(),
            temp0.index(),
        );
        rt::check!(_cmp, V8_Fatal, c"output()->at(0).output.index() == temp0.index()");
        let _cmp = base_CmpEQImpl_T_T_424_3247d(
            (*vector_RegisterTransfer::__Cr_at_usize_const_2bde3(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                1,
            ))
            .bytecode,
            bytecode::kMov,
        );
        rt::check!(_cmp, V8_Fatal, c"output()->at(1).bytecode == Bytecode::kMov");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*vector_RegisterTransfer::__Cr_at_usize_const_2bde3(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                1,
            ))
            .input
            .index(),
            parameter.index(),
        );
        rt::check!(_cmp, V8_Fatal, c"output()->at(1).input.index() == parameter.index()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*vector_RegisterTransfer::__Cr_at_usize_const_2bde3(
                BytecodeRegisterOptimizerTest::output(this as *mut BytecodeRegisterOptimizerTest),
                1,
            ))
            .output
            .index(),
            temp1.index(),
        );
        rt::check!(_cmp, V8_Fatal, c"output()->at(1).output.index() == temp1.index()");
    }
}

pub static BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test_test_info_() {
    *BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7ed4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeRegisterOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RangeOfTemporariesMaterializedForInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    194,
                );
                t_2.live()
            },
            GetTypeId_BytecodeRegisterOptimizerTest(),
            SuiteApiResolver::<BytecodeRegisterOptimizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                194,
            ),
            SuiteApiResolver::<BytecodeRegisterOptimizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-register-optimizer-unittest.cc".as_ptr(),
                194,
            ),
            unique_ptr_7ed4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test>,
                >(TestFactoryImpl::<
                    BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test,
                >::internal_new_97947());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeRegisterOptimizerTest_RangeOfTemporariesMaterializedForInput_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeRegisterOptimizerTest::dtor(this as *mut BytecodeRegisterOptimizerTest);
    }
}
