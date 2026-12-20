// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/codegen/icache-unittest.cc

use crate::include::v8_internal::KB;
use crate::include::v8_platform::PageAllocator;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::base::strong_alias::CodeObjectRequired;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::flush_instruction_cache::FlushInstructionCache_void_ptr;
use crate::src::codegen::x64::assembler_x64::{Assembler, Immediate};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{kCArgRegs, rax};
use crate::src::common::code_memory_access::RwxMemoryWriteScopeForTesting;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::HandleScope;
use crate::src::utils::allocation::{GetPlatformPageAllocator, SetPermissions_void_ptr, jit_permission};
use crate::test_::common::assembler_tester::{AllocateAssemblerBuffer, AssemblerBufferWriteScope, TestingAssemblerBuffer};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_5247_712_25247, __Cr_unique_ptr_8ec1_f8ec1, make_unique_44c4, make_unique_a068, unique_ptr_45bf,
    unique_ptr_7c18,
};
use crate::test_::unittests::copies::src::execution::simulator::GeneratedCode_i32_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    internal_GetTypeId_TestWithIsolate_417_06a64, internal_SuiteApiResolver_TestWithIsolate_ac8b2,
};
use crate::test_::unittests::test_utils::{internal_TestWithIsolate, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub const kNumInstr: i32 = 100;

pub const kNumIterations: i32 = 5;

pub const kBufferSize: i32 = 8 * KB;

pub unsafe fn FloodWithInc(isolate: *mut Isolate, buffer: *mut TestingAssemblerBuffer) {
    rt::large!(masm, MacroAssembler);
    MacroAssembler::ctor(masm, isolate, CodeObjectRequired::new(true), TestingAssemblerBuffer::CreateView(buffer));
    let _masm = rt::guard(masm);
    Assembler::movl_Register_Register(masm as *mut Assembler, rax, (*kCArgRegs.p())[0]);
    for _ in 0..kNumInstr {
        Assembler::addl_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(1));
    }
    MacroAssembler::Ret(masm);
    let mut desc = CodeDesc::new();
    Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
}

pub unsafe fn FloodWithNop(isolate: *mut Isolate, buffer: *mut TestingAssemblerBuffer) {
    rt::large!(masm, MacroAssembler);
    MacroAssembler::ctor(masm, isolate, CodeObjectRequired::new(true), TestingAssemblerBuffer::CreateView(buffer));
    let _masm = rt::guard(masm);
    Assembler::movl_Register_Register(masm as *mut Assembler, rax, (*kCArgRegs.p())[0]);
    for _ in 0..kNumInstr {
        Assembler::nop(masm as *mut Assembler);
    }
    MacroAssembler::Ret(masm);
    let mut desc = CodeDesc::new();
    Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICacheTest_TestFlushICacheOfWritable_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICacheTest_TestFlushICacheOfWritable_Test_vtable {
    pub destroy: unsafe fn(*mut ICacheTest_TestFlushICacheOfWritable_Test),
    pub delete: unsafe fn(*mut ICacheTest_TestFlushICacheOfWritable_Test),
    pub SetUp: unsafe fn(*mut ICacheTest_TestFlushICacheOfWritable_Test),
    pub TearDown: unsafe fn(*mut ICacheTest_TestFlushICacheOfWritable_Test),
    pub TestBody: unsafe fn(*mut ICacheTest_TestFlushICacheOfWritable_Test),
    pub Setup: unsafe fn(*mut ICacheTest_TestFlushICacheOfWritable_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ICacheTest_TestFlushICacheOfWritable_Test_VTABLE: rt::Const<(
    rt::VTable<ICacheTest_TestFlushICacheOfWritable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ICacheTest_TestFlushICacheOfWritable_Test_vtable {
        destroy: ICacheTest_TestFlushICacheOfWritable_Test::dtor,
        delete: |p0| unsafe {
            ICacheTest_TestFlushICacheOfWritable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ICacheTest_TestFlushICacheOfWritable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ICacheTest_TestFlushICacheOfWritable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ICacheTest_TestFlushICacheOfWritable_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let _handles = rt::scoped(HandleScope::new(isolate));
        for _ in 0..kNumIterations {
            let mut buffer = AllocateAssemblerBuffer(
                kBufferSize as usize,
                std::ptr::null_mut::<rt::c_void>(),
                jit_permission::kMapAsJittable,
            );
            let _buffer = rt::guard(&raw mut buffer);
            // Allow calling the function from C++.
            let this_1 = buffer.op_arrow() as *const TestingAssemblerBuffer;
            let mut f = GeneratedCode_i32_i32::FromBuffer(isolate, TestingAssemblerBuffer::start(this_1));
            {
                let mut rw_buffer_scope = rt::room!(AssemblerBufferWriteScope);
                AssemblerBufferWriteScope::ctor(
                    &raw mut rw_buffer_scope,
                    buffer.op_deref_TestingAssemblerBuffer_ptr_0(),
                );
                let _rw_buffer_scope = rt::guard(&raw mut rw_buffer_scope);
                FloodWithInc(isolate, buffer.get());
                let this_2 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                FlushInstructionCache_void_ptr(TestingAssemblerBuffer::start(this_2) as *mut rt::c_void, {
                    let this_3 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                    TestingAssemblerBuffer::size(this_3)
                }
                    as usize);
            }
            let _cmp = CmpEQImpl_i32_i32(23 + kNumInstr, GeneratedCode_i32_i32::Call(&raw mut f, 23));
            rt::check!(_cmp, V8_Fatal, c"23 + kNumInstr == f.Call(23)");
            {
                let mut rw_buffer_scope = rt::room!(AssemblerBufferWriteScope);
                AssemblerBufferWriteScope::ctor(
                    &raw mut rw_buffer_scope,
                    buffer.op_deref_TestingAssemblerBuffer_ptr_0(),
                );
                let _rw_buffer_scope_2 = rt::guard(&raw mut rw_buffer_scope);
                FloodWithNop(isolate, buffer.get());
                let this_4 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                FlushInstructionCache_void_ptr(TestingAssemblerBuffer::start(this_4) as *mut rt::c_void, {
                    let this_5 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                    TestingAssemblerBuffer::size(this_5)
                }
                    as usize);
            }
            let _cmp = CmpEQImpl_i32_i32(23, GeneratedCode_i32_i32::Call(&raw mut f, 23));
            rt::check!(_cmp, V8_Fatal, c"23 == f.Call(23)");
        }
    }
}

pub static ICacheTest_TestFlushICacheOfWritable_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ICacheTest_TestFlushICacheOfWritable_Test_test_info_() {
    *ICacheTest_TestFlushICacheOfWritable_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7c18);
        string::ctor_0(t_1.p(), c"ICacheTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestFlushICacheOfWritable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/codegen/icache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    104,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/codegen/icache-unittest.cc".as_ptr(),
                104,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/codegen/icache-unittest.cc".as_ptr(),
                104,
            ),
            unique_ptr_7c18::release({
                *t_4.p() = make_unique_44c4();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ICacheTest_TestFlushICacheOfWritable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICacheTest_TestFlushICacheOfExecutable_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICacheTest_TestFlushICacheOfExecutable_Test_vtable {
    pub destroy: unsafe fn(*mut ICacheTest_TestFlushICacheOfExecutable_Test),
    pub delete: unsafe fn(*mut ICacheTest_TestFlushICacheOfExecutable_Test),
    pub SetUp: unsafe fn(*mut ICacheTest_TestFlushICacheOfExecutable_Test),
    pub TearDown: unsafe fn(*mut ICacheTest_TestFlushICacheOfExecutable_Test),
    pub TestBody: unsafe fn(*mut ICacheTest_TestFlushICacheOfExecutable_Test),
    pub Setup: unsafe fn(*mut ICacheTest_TestFlushICacheOfExecutable_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ICacheTest_TestFlushICacheOfExecutable_Test_VTABLE: rt::Const<(
    rt::VTable<ICacheTest_TestFlushICacheOfExecutable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ICacheTest_TestFlushICacheOfExecutable_Test_vtable {
        destroy: ICacheTest_TestFlushICacheOfExecutable_Test::dtor,
        delete: |p0| unsafe {
            ICacheTest_TestFlushICacheOfExecutable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ICacheTest_TestFlushICacheOfExecutable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ICacheTest_TestFlushICacheOfExecutable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ICacheTest_TestFlushICacheOfExecutable_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let _handles = rt::scoped(HandleScope::new(isolate));
        for _ in 0..kNumIterations {
            let mut buffer = AllocateAssemblerBuffer(
                kBufferSize as usize,
                std::ptr::null_mut::<rt::c_void>(),
                jit_permission::kMapAsJittable,
            );
            let _buffer = rt::guard(&raw mut buffer);
            // Allow calling the function from C++.
            let this_1 = buffer.op_arrow() as *const TestingAssemblerBuffer;
            let mut f = GeneratedCode_i32_i32::FromBuffer(isolate, TestingAssemblerBuffer::start(this_1));
            rt::check!(SetPermissions_void_ptr(GetPlatformPageAllocator(), {
                let this_2 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_2)
            } as *mut rt::c_void, {
                let this_3 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::size(this_3)
            } as usize, PageAllocator::kReadWrite), V8_Fatal, c"SetPermissions(GetPlatformPageAllocator(), buffer->start(), buffer->size(), v8::PageAllocator::kReadWrite)");
            FloodWithInc(isolate, buffer.get());
            rt::check!(SetPermissions_void_ptr(GetPlatformPageAllocator(), {
                let this_4 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_4)
            } as *mut rt::c_void, {
                let this_5 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::size(this_5)
            } as usize, PageAllocator::kReadExecute), V8_Fatal, c"SetPermissions(GetPlatformPageAllocator(), buffer->start(), buffer->size(), v8::PageAllocator::kReadExecute)");
            let this_6 = buffer.op_arrow() as *const TestingAssemblerBuffer;
            FlushInstructionCache_void_ptr(TestingAssemblerBuffer::start(this_6) as *mut rt::c_void, {
                let this_7 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::size(this_7)
            }
                as usize);
            let _cmp = CmpEQImpl_i32_i32(23 + kNumInstr, GeneratedCode_i32_i32::Call(&raw mut f, 23));
            rt::check!(_cmp, V8_Fatal, c"23 + kNumInstr == f.Call(23)");
            rt::check!(SetPermissions_void_ptr(GetPlatformPageAllocator(), {
                let this_8 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_8)
            } as *mut rt::c_void, {
                let this_9 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::size(this_9)
            } as usize, PageAllocator::kReadWrite), V8_Fatal, c"SetPermissions(GetPlatformPageAllocator(), buffer->start(), buffer->size(), v8::PageAllocator::kReadWrite)");
            FloodWithNop(isolate, buffer.get());
            rt::check!(SetPermissions_void_ptr(GetPlatformPageAllocator(), {
                let this_10 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_10)
            } as *mut rt::c_void, {
                let this_11 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::size(this_11)
            } as usize, PageAllocator::kReadExecute), V8_Fatal, c"SetPermissions(GetPlatformPageAllocator(), buffer->start(), buffer->size(), v8::PageAllocator::kReadExecute)");
            let this_12 = buffer.op_arrow() as *const TestingAssemblerBuffer;
            FlushInstructionCache_void_ptr(TestingAssemblerBuffer::start(this_12) as *mut rt::c_void, {
                let this_13 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::size(this_13)
            }
                as usize);
            let _cmp = CmpEQImpl_i32_i32(23, GeneratedCode_i32_i32::Call(&raw mut f, 23));
            rt::check!(_cmp, V8_Fatal, c"23 == f.Call(23)");
        }
    }
}

pub static ICacheTest_TestFlushICacheOfExecutable_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ICacheTest_TestFlushICacheOfExecutable_Test_test_info_() {
    *ICacheTest_TestFlushICacheOfExecutable_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_45bf);
        string::ctor_0(t_1.p(), c"ICacheTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestFlushICacheOfExecutable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/codegen/icache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    148,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/codegen/icache-unittest.cc".as_ptr(),
                148,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/codegen/icache-unittest.cc".as_ptr(),
                148,
            ),
            unique_ptr_45bf::release({
                *t_4.p() = __Cr_make_unique_5247_712_25247();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ICacheTest_TestFlushICacheOfExecutable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICacheTest_TestFlushICacheOfWritableAndExecutable_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICacheTest_TestFlushICacheOfWritableAndExecutable_Test_vtable {
    pub destroy: unsafe fn(*mut ICacheTest_TestFlushICacheOfWritableAndExecutable_Test),
    pub delete: unsafe fn(*mut ICacheTest_TestFlushICacheOfWritableAndExecutable_Test),
    pub SetUp: unsafe fn(*mut ICacheTest_TestFlushICacheOfWritableAndExecutable_Test),
    pub TearDown: unsafe fn(*mut ICacheTest_TestFlushICacheOfWritableAndExecutable_Test),
    pub TestBody: unsafe fn(*mut ICacheTest_TestFlushICacheOfWritableAndExecutable_Test),
    pub Setup: unsafe fn(
        *mut ICacheTest_TestFlushICacheOfWritableAndExecutable_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ICacheTest_TestFlushICacheOfWritableAndExecutable_Test_VTABLE: rt::Const<(
    rt::VTable<ICacheTest_TestFlushICacheOfWritableAndExecutable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ICacheTest_TestFlushICacheOfWritableAndExecutable_Test_vtable {
        destroy: ICacheTest_TestFlushICacheOfWritableAndExecutable_Test::dtor,
        delete: |p0| unsafe {
            ICacheTest_TestFlushICacheOfWritableAndExecutable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ICacheTest_TestFlushICacheOfWritableAndExecutable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ICacheTest_TestFlushICacheOfWritableAndExecutable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ICacheTest_TestFlushICacheOfWritableAndExecutable_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let _handles = rt::scoped(HandleScope::new(isolate));
        for _ in 0..kNumIterations {
            let mut buffer = AllocateAssemblerBuffer(
                kBufferSize as usize,
                std::ptr::null_mut::<rt::c_void>(),
                jit_permission::kMapAsJittable,
            );
            let _buffer = rt::guard(&raw mut buffer);
            // Allow calling the function from C++.
            let this_1 = buffer.op_arrow() as *const TestingAssemblerBuffer;
            let mut f = GeneratedCode_i32_i32::FromBuffer(isolate, TestingAssemblerBuffer::start(this_1));
            TestingAssemblerBuffer::MakeWritableAndExecutable(buffer.op_arrow());
            {
                let mut rw_scope = rt::room!(RwxMemoryWriteScopeForTesting);
                RwxMemoryWriteScopeForTesting::ctor(&raw mut rw_scope);
                let _rw_scope = rt::guard(&raw mut rw_scope);
                FloodWithInc(isolate, buffer.get());
                let this_2 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                FlushInstructionCache_void_ptr(TestingAssemblerBuffer::start(this_2) as *mut rt::c_void, {
                    let this_3 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                    TestingAssemblerBuffer::size(this_3)
                }
                    as usize);
            }
            let _cmp = CmpEQImpl_i32_i32(23 + kNumInstr, GeneratedCode_i32_i32::Call(&raw mut f, 23));
            rt::check!(_cmp, V8_Fatal, c"23 + kNumInstr == f.Call(23)");
            {
                let mut rw_scope = rt::room!(RwxMemoryWriteScopeForTesting);
                RwxMemoryWriteScopeForTesting::ctor(&raw mut rw_scope);
                let _rw_scope_2 = rt::guard(&raw mut rw_scope);
                FloodWithNop(isolate, buffer.get());
                let this_4 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                FlushInstructionCache_void_ptr(TestingAssemblerBuffer::start(this_4) as *mut rt::c_void, {
                    let this_5 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                    TestingAssemblerBuffer::size(this_5)
                }
                    as usize);
            }
            let _cmp = CmpEQImpl_i32_i32(23, GeneratedCode_i32_i32::Call(&raw mut f, 23));
            rt::check!(_cmp, V8_Fatal, c"23 == f.Call(23)");
        }
    }
}

pub static ICacheTest_TestFlushICacheOfWritableAndExecutable_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ICacheTest_TestFlushICacheOfWritableAndExecutable_Test_test_info_() {
    *ICacheTest_TestFlushICacheOfWritableAndExecutable_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8ec1_f8ec1);
        string::ctor_0(t_1.p(), c"ICacheTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestFlushICacheOfWritableAndExecutable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/codegen/icache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    180,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/codegen/icache-unittest.cc".as_ptr(),
                180,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/codegen/icache-unittest.cc".as_ptr(),
                180,
            ),
            __Cr_unique_ptr_8ec1_f8ec1::release({
                *t_4.p() = make_unique_a068();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ICacheTest_TestFlushICacheOfWritableAndExecutable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}
