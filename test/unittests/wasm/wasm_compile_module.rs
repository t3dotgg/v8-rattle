// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-compile-module.h

use crate::include::libplatform::libplatform::message_loop_behavior;
use crate::include::v8_wasm::WasmStreaming_ModuleCachingInterface;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr_atomic_d82f7};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__functional::function::{__Cr_function_703b7, __policy_storage};
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::common::globals::kMaxInt;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::PumpMessageLoop;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Print;
use crate::src::objects::union::JSAny;
use crate::src::wasm::streaming_decoder::StreamingDecoder;
use crate::src::wasm::wasm_engine::{CompilationResultResolver, GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_objects::WasmModuleObject;
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::test_::unittests::copies::lib::__memory::shared_ptr::make_shared_TestResolver_0;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperGE_usize_usize;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{AssertHelper, EqHelper};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::src::gtest::GetBoolAssertionFailureMessage;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompileHelper {
    pub _empty: u8,
}

impl WasmCompileHelper {
    #[inline]
    pub unsafe fn SyncCompile(isolate: *mut Isolate, bytes: *mut UniqueArray<u8, *const u8>) {
        rt::local!(thrower, ErrorThrower);
        ErrorThrower::ctor(thrower, isolate, c"WasmCompileHelper::SyncCompile".as_ptr());
        let _thrower = rt::guard(thrower);
        {
            rt::temp!(t_1, CompileTimeImports);
            rt::temp!(t_2, UniqueArray<u8, *const u8>);
            WasmEngine::SyncCompile(
                GetWasmEngine(),
                isolate,
                WasmEnabledFeatures::All(),
                {
                    CompileTimeImports::ctor(t_1.p());
                    t_1.live()
                },
                thrower,
                {
                    UniqueArray::<u8, *const u8>::base_ctor_T_79_54fb1(t_2.p(), bytes);
                    t_2.live()
                },
                basic_string_view::<i8, char_traits_i8>::new(),
                MaybeDirectHandle::<Map>::new(),
            );
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ErrorThrower::error(thrower)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_5 = Message::op_shl_const_i8(t_3.live(), ErrorThrower::error_msg(thrower)) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-compile-module.h".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        29,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"thrower.error()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn AsyncCompile(isolate: *mut Isolate, bytes: *mut UniqueArray<u8, *const u8>) {
        let mut resolver = make_shared_TestResolver_0();
        let _resolver = rt::guard(&raw mut resolver);
        {
            rt::temp!(t_1, CompileTimeImports);
            rt::temp!(t_2, UniqueArray<u8, *const u8>);
            WasmEngine::AsyncCompile(
                GetWasmEngine(),
                isolate,
                WasmEnabledFeatures::All(),
                {
                    CompileTimeImports::ctor(t_1.p());
                    t_1.live()
                },
                <shared_ptr<CompilationResultResolver>>::__Cr_new_T_407_d4e4d::<WasmCompileHelper_TestResolver>(
                    resolver,
                ),
                {
                    UniqueArray::<u8, *const u8>::base_ctor_T_79_54fb1(t_2.p(), bytes);
                    t_2.live()
                },
                c"WasmCompileHelper::AsyncCompile".as_ptr(),
            );
        }
        while WasmCompileHelper_TestResolver::pending(resolver.op_arrow()) {
            PumpMessageLoop(
                V8::GetCurrentPlatform(),
                isolate as *mut crate::include::v8_isolate::Isolate,
                message_loop_behavior::kDoNotWait,
            );
        }
    }

    #[inline]
    pub unsafe fn StreamingCompile(isolate: *mut Isolate, bytes: base_Vector_d161b<u8>) {
        let mut resolver = make_shared_TestResolver_0();
        let _resolver = rt::guard(&raw mut resolver);
        let mut streaming_decoder: shared_ptr<StreamingDecoder> = {
            rt::temp!(t_1, CompileTimeImports);
            WasmEngine::StartStreamingCompilation(
                GetWasmEngine(),
                WasmEnabledFeatures::All(),
                {
                    CompileTimeImports::ctor(t_1.p());
                    t_1.live()
                },
                c"StreamingCompile".as_ptr(),
                <shared_ptr<CompilationResultResolver>>::__Cr_new_T_407_d4e4d::<WasmCompileHelper_TestResolver>(
                    resolver,
                ),
            )
        };
        let _streaming_decoder = rt::guard(&raw mut streaming_decoder);
        StreamingDecoder::InitializeIsolateSpecificInfo(streaming_decoder.op_arrow(), isolate);
        let rng = Isolate::random_number_generator(isolate);
        let mut remaining_bytes = bytes;
        while !remaining_bytes.empty() {
            // Split randomly; with 10% probability do not split.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_usize_usize(
                    &raw mut gtest_ar,
                    c"size_t{kMaxInt / 2}".as_ptr(),
                    c"remaining_bytes.size()".as_ptr(),
                    &((kMaxInt / 2) as usize),
                    &remaining_bytes.size(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_2, Message);
                        rt::temp!(t_4, AssertHelper);
                        Message::ctor(t_2.p());
                        let a_3 = t_2.live() as *const Message;
                        AssertHelper::ctor(
                            t_4.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/wasm/wasm-compile-module.h".as_ptr(),
                            56,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_4.live(), a_3);
                    }
                    return;
                }
            }
            let split_point: usize = if remaining_bytes.size() == 1 || RandomNumberGenerator::NextInt_i32(rng, 10) == 0
            {
                remaining_bytes.size()
            } else {
                1i32.wrapping_add(RandomNumberGenerator::NextInt_i32(
                    rng,
                    remaining_bytes.size().wrapping_sub(1) as i32,
                )) as usize
            };
            StreamingDecoder::OnBytesReceived(streaming_decoder.op_arrow(), remaining_bytes.SubVector(0, split_point));
            base_Vector_d161b::<u8>::op_add_assign(&raw mut remaining_bytes, split_point);
        }
        StreamingDecoder::Finish(streaming_decoder.op_arrow(), &mut rt::scoped(__Cr_function_703b7::<*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface>::__Cr_new_5da57()).0, false);
        while WasmCompileHelper_TestResolver::pending(resolver.op_arrow()) {
            PumpMessageLoop(
                V8::GetCurrentPlatform(),
                isolate as *mut crate::include::v8_isolate::Isolate,
                message_loop_behavior::kDoNotWait,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompileHelper_TestResolver_vtable {
    pub OnCompilationSucceeded: unsafe fn(*mut WasmCompileHelper_TestResolver, usize),
    pub OnCompilationFailed: unsafe fn(*mut WasmCompileHelper_TestResolver, usize),
    pub destroy: unsafe fn(*mut WasmCompileHelper_TestResolver),
    pub delete: unsafe fn(*mut WasmCompileHelper_TestResolver),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompileHelper_TestResolver {
    pub base: CompilationResultResolver,
    pub pending_: __Cr_atomic_d82f7<bool>,
}

pub static WasmCompileHelper_TestResolver_VTABLE: rt::Const<(rt::VTable<WasmCompileHelper_TestResolver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCompileHelper_TestResolver_vtable {
            OnCompilationSucceeded: |p0, p1| unsafe {
                WasmCompileHelper_TestResolver::OnCompilationSucceeded(p0, rt::same_bytes(p1))
            },
            OnCompilationFailed: |p0, p1| unsafe {
                WasmCompileHelper_TestResolver::OnCompilationFailed(p0, rt::same_bytes(p1))
            },
            destroy: WasmCompileHelper_TestResolver::dtor,
            delete: |p0| unsafe {
                WasmCompileHelper_TestResolver::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl WasmCompileHelper_TestResolver {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: CompilationResultResolver::new(),
            pending_: <__Cr_atomic_d82f7<bool>>::__Cr_new_T_e4ee5(true),
        };
        this.base.vptr = &raw const WasmCompileHelper_TestResolver_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompilationResultResolver::dtor(this as *mut CompilationResultResolver); }

    #[inline]
    pub unsafe fn OnCompilationSucceeded(this: *mut Self, module: DirectHandle<WasmModuleObject>) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(module.is_null()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-compile-module.h".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        78,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"module.is_null()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"true".as_ptr(),
                c"pending_.exchange(false, std::memory_order_relaxed)".as_ptr(),
                &true,
                &<__Cr___atomic_base_65f19<bool>>::exchange(
                    &raw mut (*this).pending_.base,
                    false,
                    memory_order_relaxed,
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/wasm/wasm-compile-module.h".as_ptr(),
                        79,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn OnCompilationFailed(this: *mut Self, error_reason: DirectHandle<JSAny>) {
        Print(error_reason.internal_op_deref_const_8c205().base);
        {
            rt::temp!(t_1, Message);
            rt::temp!(t_3, AssertHelper);
            Message::ctor(t_1.p());
            let a_2 = t_1.live() as *const Message;
            AssertHelper::ctor(
                t_3.p(),
                TestPartResult::kFatalFailure,
                c"../../test/unittests/wasm/wasm-compile-module.h".as_ptr(),
                84,
                c"Failed".as_ptr(),
            );
            AssertHelper::op_assign(t_3.live(), a_2);
        }
    }

    #[inline]
    pub unsafe fn pending(this: *const Self) -> bool {
        <__Cr___atomic_base_65f19<bool>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).pending_.base,
            memory_order_relaxed,
        )
    }
}
