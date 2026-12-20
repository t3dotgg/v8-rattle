// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-compile-module.h

use crate::experimental::redline::fast::scope::New;
use crate::include::v8_isolate;
use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_wasm::ModuleCachingInterface;
use crate::lib::atomic::{AtomicBaseBool, MEMORY_ORDER_RELAXED, atomic};
use crate::lib::functional::{__policy_storage, function};
use crate::lib::memory::{make_shared_2, shared_ptr};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::ConstVector;
use crate::src::common::globals::MAX_INT;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::pump_message_loop;
use crate::src::objects::map::Map;
use crate::src::objects::objects::print;
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::src::wasm::streaming_decoder::StreamingDecoder;
use crate::src::wasm::wasm_engine::{CompilationResultResolver, WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_objects::WasmModuleObject;
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ge_usize_usize;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{AssertHelper, EqHelper};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompileHelper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompileHelperTestResolver {
    pub base: CompilationResultResolver,
    pub pending: atomic<bool, AtomicBaseBool>,
}

impl WasmCompileHelperTestResolver {
    #[inline]
    pub unsafe fn on_compilation_succeeded(this: *mut Self, module: DirectHandle<WasmModuleObject>) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(module.is_null()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/wasm-compile-module.h".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        78,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"module.is_null()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<bool, bool>(
                &raw mut gtest_ar,
                c"true".as_ptr(),
                c"pending_.exchange(false, std::memory_order_relaxed)".as_ptr(),
                &true,
                &AtomicBaseBool::exchange(&raw mut (*this).pending.base, false, MEMORY_ORDER_RELAXED),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/wasm/wasm-compile-module.h".as_ptr(),
                        79,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn on_compilation_failed(this: *mut Self, error_reason: DirectHandle<UnionHeapNumberBigInt>) {
        print(error_reason.deref_3().base);
        {
            rt::temp!(t, Message);
            rt::temp!(t_2, AssertHelper);
            Message::construct(t.p());
            let a = t.live() as *const Message;
            AssertHelper::construct(
                t_2.p(),
                TestPartResultType::FatalFailure,
                c"../../test/unittests/wasm/wasm-compile-module.h".as_ptr(),
                84,
                c"Failed".as_ptr(),
            );
            AssertHelper::assign(t_2.live(), a);
        }
        return;
    }

    #[inline]
    pub unsafe fn pending(this: *const Self) -> bool {
        AtomicBaseBool::load(&raw const (*this).pending.base, MEMORY_ORDER_RELAXED)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompileHelperTestResolverVtable {
    pub on_compilation_succeeded: unsafe fn(*mut WasmCompileHelperTestResolver, usize),
    pub on_compilation_failed: unsafe fn(*mut WasmCompileHelperTestResolver, usize),
    pub destroy: unsafe fn(*mut WasmCompileHelperTestResolver),
    pub delete: unsafe fn(*mut WasmCompileHelperTestResolver),
}

impl WasmCompileHelper {
    #[inline]
    pub unsafe fn sync_compile(isolate: *mut Isolate, bytes: *mut UniqueArray<u8, *const u8>) {
        rt::object!(thrower = ErrorThrower::construct(isolate, c"WasmCompileHelper::SyncCompile".as_ptr()));
        {
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_2, UniqueArray<u8, *const u8>);
            WasmEngine::sync_compile(
                get_wasm_engine(),
                isolate,
                WasmEnabledFeatures::all(),
                {
                    CompileTimeImports::construct(t.p());
                    t.live()
                },
                thrower,
                {
                    UniqueArray::<u8, *const u8>::construct(t_2.p(), bytes);
                    t_2.live()
                },
                basic_string_view::<i8, CharTraitsI8>::new(),
                MaybeDirectHandle::<Map>::new(),
            );
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ErrorThrower::error(thrower)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_i8_const(t.live(), ErrorThrower::error_msg(thrower)) as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/wasm-compile-module.h".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        29,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"thrower.error()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn async_compile(isolate: *mut Isolate, bytes: *mut UniqueArray<u8, *const u8>) {
        rt::scoped!(
            shared_ptr<WasmCompileHelperTestResolver>,
            resolver = make_shared_2::<WasmCompileHelperTestResolver>()
        );
        {
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_2, UniqueArray<u8, *const u8>);
            WasmEngine::async_compile(
                get_wasm_engine(),
                isolate,
                WasmEnabledFeatures::all(),
                {
                    CompileTimeImports::construct(t.p());
                    t.live()
                },
                <shared_ptr<CompilationResultResolver>>::from_shared_ptr::<WasmCompileHelperTestResolver>(resolver),
                {
                    UniqueArray::<u8, *const u8>::construct(t_2.p(), bytes);
                    t_2.live()
                },
                c"WasmCompileHelper::AsyncCompile".as_ptr(),
            );
        }
        while WasmCompileHelperTestResolver::pending(resolver.arrow()) {
            pump_message_loop(
                V8::get_current_platform(),
                isolate as *mut v8_isolate::Isolate,
                MessageLoopBehavior::DoNotWait,
            );
        }
    }

    #[inline]
    pub unsafe fn streaming_compile(isolate: *mut Isolate, bytes: ConstVector<u8>) {
        rt::scoped!(
            shared_ptr<WasmCompileHelperTestResolver>,
            resolver = make_shared_2::<WasmCompileHelperTestResolver>()
        );
        rt::scoped!(
            shared_ptr<StreamingDecoder>,
            streaming_decoder = {
                rt::temp!(t, CompileTimeImports);
                WasmEngine::start_streaming_compilation(
                    get_wasm_engine(),
                    WasmEnabledFeatures::all(),
                    {
                        CompileTimeImports::construct(t.p());
                        t.live()
                    },
                    c"StreamingCompile".as_ptr(),
                    <shared_ptr<CompilationResultResolver>>::from_shared_ptr::<WasmCompileHelperTestResolver>(resolver),
                )
            }
        );
        StreamingDecoder::initialize_isolate_specific_info(streaming_decoder.arrow(), isolate);
        let rng = Isolate::random_number_generator(isolate);
        let mut remaining_bytes = bytes;
        while !remaining_bytes.empty() {
            // Split randomly; with 10% probability do not split.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_usize_usize(
                    &raw mut gtest_ar,
                    c"size_t{kMaxInt / 2}".as_ptr(),
                    c"remaining_bytes.size()".as_ptr(),
                    &((MAX_INT / 2) as usize),
                    &remaining_bytes.size(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/wasm/wasm-compile-module.h".as_ptr(),
                            56,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            let split_point: usize =
                if remaining_bytes.size() == 1 || RandomNumberGenerator::next_int_with_max(rng, 10) == 0 {
                    remaining_bytes.size()
                } else {
                    1i32.wrapping_add(RandomNumberGenerator::next_int_with_max(
                        rng,
                        remaining_bytes.size().wrapping_sub(1) as i32,
                    )) as usize
                };
            StreamingDecoder::on_bytes_received(streaming_decoder.arrow(), remaining_bytes.sub_vector(0, split_point));
            ConstVector::<u8>::add_assign(&raw mut remaining_bytes, split_point);
        }
        StreamingDecoder::finish(
            streaming_decoder.arrow(),
            &mut rt::scoped(function::<*const __policy_storage, *mut ModuleCachingInterface>::new()).0,
            false,
        );
        while WasmCompileHelperTestResolver::pending(resolver.arrow()) {
            pump_message_loop(
                V8::get_current_platform(),
                isolate as *mut v8_isolate::Isolate,
                MessageLoopBehavior::DoNotWait,
            );
        }
    }
}

impl WasmCompileHelperTestResolver {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: CompilationResultResolver::new(), pending: atomic::<bool, AtomicBaseBool>::from_d(true) };
        this.base.vptr = &raw const WASM_COMPILE_HELPER_TEST_RESOLVER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CompilationResultResolver::destroy(this as *mut CompilationResultResolver);
    }
}

pub static WASM_COMPILE_HELPER_TEST_RESOLVER_VTABLE: rt::Const<(rt::VTable<WasmCompileHelperTestResolverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCompileHelperTestResolverVtable {
            on_compilation_succeeded: |p0, p1| unsafe {
                WasmCompileHelperTestResolver::on_compilation_succeeded(p0, rt::same_bytes(p1))
            },
            on_compilation_failed: |p0, p1| unsafe {
                WasmCompileHelperTestResolver::on_compilation_failed(p0, rt::same_bytes(p1))
            },
            destroy: WasmCompileHelperTestResolver::destroy,
            delete: |p0| unsafe {
                WasmCompileHelperTestResolver::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl New for WasmCompileHelperTestResolver {
    #[inline(always)]
    unsafe fn new() -> Self { WasmCompileHelperTestResolver::new() }
}
