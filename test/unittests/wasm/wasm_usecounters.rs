// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-usecounters.cc

use crate::include::v8_isolate;
use crate::include::v8_isolate::UseCounterFeature;
use crate::lib::initializer_list::{InitializerListUseCounterFeature, initializer_list};
use crate::lib::map::MapI32UseCounterFeature;
use crate::lib::memory::allocator;
use crate::lib::string::basic_string;
use crate::lib::utility::pair;
use crate::opaque::SharedFlagTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of_2};
use crate::src::base::vector::ConstVector;
use crate::src::codegen::signature::Signature;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::HandleScope;
use crate::src::wasm::struct_types::{ComputeOffsets, StructTypeBaseBuilderImplStructTypeZone};
use crate::src::wasm::value_type::{Exactness, HeapType, NO_SUPER_TYPE, RefTypeKind, ValueType, WASM_ANY_REF, WASM_I32};
use crate::src::wasm::wasm_constants::FUNC_REF_CODE;
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_opcodes::{
    EXPR_DROP, EXPR_END, EXPR_I32_CONST, EXPR_LOCAL_GET, EXPR_REF_NULL, EXPR_REF_TEST, EXPR_STRUCT_NEW, GC_PREFIX,
};
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::to_byte;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    UnorderedElementsAreArrayMatcher, unordered_elements_are_array,
};
use crate::test_::unittests::test_utils::{WithInternalIsolateMixinCompileType, WithZoneMixin};
use crate::test_::unittests::wasm::wasm_compile_module::WasmCompileHelper;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, make_predicate_formatter_from_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestSetupShouldBeSpelledSetUp, UnitTest, WithParamInterface, WithParamInterface_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::values_5;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, ParameterizedTestSuiteInfoVtable, ParameterizedTestSuiteRegistry, TestMetaFactoryBase,
    TestMetaFactoryVtable, TestParamInfo, ValueArray_2,
};
use rt::offset_of;

impl CompileType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn compile_type(number: u32) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompileType {
    Sync,
    Async,
    Streaming,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinCompileType>,
    pub buffer: ZoneBuffer,
    pub scope: HandleScope,
    pub builder: WasmModuleBuilder,
    pub sigs: TestSignatures,
}

impl WasmUseCounterTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WASM_USE_COUNTER_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base.base.base.base_with_param_interface.vptr =
            &raw const WASM_USE_COUNTER_TEST_VTABLE.0.1.slots as *const rt::Table;
        WasmModuleBuilder::destroy(&raw mut (*this).builder);
        HandleScope::destroy(&raw mut (*this).scope);
        WithZoneMixin::<WithInternalIsolateMixinCompileType>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinCompileType>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinCompileType>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinCompileType>,
        );
        *(this as *mut *const rt::Table) = &raw const WASM_USE_COUNTER_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base.base.base.base_with_param_interface.vptr =
            &raw const WASM_USE_COUNTER_TEST_VTABLE.0.1.slots as *const rt::Table;
        (*this).buffer = ZoneBuffer::new(
            WithZoneMixin::<WithInternalIsolateMixinCompileType>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinCompileType>,
            ),
            ZoneBuffer::INITIAL_SIZE,
        );
        (*this).scope = HandleScope::new(WithInternalIsolateMixinCompileType::isolate_compile_type(
            this as *const WithInternalIsolateMixinCompileType,
        ));
        WasmModuleBuilder::construct(
            &raw mut (*this).builder,
            WithZoneMixin::<WithInternalIsolateMixinCompileType>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinCompileType>,
            ),
        );
        Isolate::set_use_counter_callback(
            WithInternalIsolateMixinCompileType::isolate_compile_type(
                this as *const WithInternalIsolateMixinCompileType,
            ),
            WasmUseCounterTestClosure::to_fn(&WasmUseCounterTestClosure { _empty: 0 }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTestClosure {
    pub _empty: u8,
}

impl WasmUseCounterTestClosure {
    #[inline]
    pub unsafe fn __invoke(isolate: *mut v8_isolate::Isolate, feature: UseCounterFeature) {
        Self::call(std::ptr::null::<Self>(), isolate, feature);
    }

    pub unsafe fn __invoke_plain(p0: *mut v8_isolate::Isolate, p1: u32) {
        Self::__invoke(p0, UseCounterFeature::use_counter_feature(p1))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut v8_isolate::Isolate, u32)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut v8_isolate::Isolate, feature: UseCounterFeature) {
        let p = MapI32UseCounterFeature::index_6(WasmUseCounterTest::get_use_counter_map(), &raw const feature);
        *p = (*p).wrapping_add(1);
    }
}

impl WasmUseCounterTest {
    #[inline]
    pub unsafe fn add_function(this: *mut Self, body: initializer_list<u8>) {
        Self::add_function_function_sig(this, TestSignatures::v_i(), body);
    }

    #[inline]
    pub unsafe fn add_function_function_sig(
        this: *mut Self,
        sig: *const Signature<ValueType>,
        body: initializer_list<u8>,
    ) {
        let f = WasmModuleBuilder::add_function(&raw mut (*this).builder, sig);
        WasmFunctionBuilder::emit_code(f, body);
        WasmModuleBuilder::write_to(&raw const (*this).builder, &raw mut (*this).buffer);
    }

    #[inline]
    pub unsafe fn compile(this: *mut Self) {
        rt::local!(bytes, UniqueArray<u8, *const u8>);
        {
            rt::temp!(t, UniqueArray<u8>);
            unique_copy_of_2::<u8, *const ZoneBuffer, ZoneBuffer>(t.p(), &raw const (*this).buffer);
            UniqueArray::<u8, *const u8>::construct_2(bytes, t.live());
        }
        let _bytes = rt::guard(bytes);
        match *WithParamInterface_2::<CompileType>::get_param() {
            CompileType::Sync => {
                rt::temp!(t, UniqueArray<u8, *const u8>);
                WasmCompileHelper::sync_compile(
                    WithInternalIsolateMixinCompileType::isolate_compile_type(
                        this as *const WithInternalIsolateMixinCompileType,
                    ),
                    {
                        UniqueArray::<u8, *const u8>::construct(t.p(), bytes);
                        t.live()
                    },
                );
            }
            CompileType::Async => {
                rt::temp!(t, UniqueArray<u8, *const u8>);
                WasmCompileHelper::async_compile(
                    WithInternalIsolateMixinCompileType::isolate_compile_type(
                        this as *const WithInternalIsolateMixinCompileType,
                    ),
                    {
                        UniqueArray::<u8, *const u8>::construct(t.p(), bytes);
                        t.live()
                    },
                );
            }
            CompileType::Streaming => {
                WasmCompileHelper::streaming_compile(
                    WithInternalIsolateMixinCompileType::isolate_compile_type(
                        this as *const WithInternalIsolateMixinCompileType,
                    ),
                    ConstVector::<u8>::from_span(UniqueArray::<u8, *const u8>::as_span(bytes)),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn check_use_counters(this: *mut Self, use_counters: InitializerListUseCounterFeature) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, UnorderedElementsAreArrayMatcher);
                rt::temp!(t_2, PredicateFormatterFromMatcher<UnorderedElementsAreArrayMatcher>);
                make_predicate_formatter_from_matcher::<UnorderedElementsAreArrayMatcher>(t_2.p(), {
                    unordered_elements_are_array(t.p(), use_counters);
                    t.live()
                });
                PredicateFormatterFromMatcher::<UnorderedElementsAreArrayMatcher>::call::<
                    MapI32UseCounterFeature,
                    UnorderedElementsAreArrayMatcher,
                    0,
                    (),
                >(
                    &raw mut gtest_ar, t_2.live(), c"GetUseCounterMap()".as_ptr(), Self::get_use_counter_map()
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn builder(this: *mut Self) -> *mut WasmModuleBuilder { &raw mut (*this).builder }

    #[inline]
    pub unsafe fn get_use_counter_map() -> *mut MapI32UseCounterFeature {
        if GLOBAL_USE_COUNTER_MAP_GUARD.begin() {
            MapI32UseCounterFeature::construct(GLOBAL_USE_COUNTER_MAP.p());
            rt::at_exit!(GLOBAL_USE_COUNTER_MAP.p());
            GLOBAL_USE_COUNTER_MAP_GUARD.end();
        }
        GLOBAL_USE_COUNTER_MAP.p()
    }
}

pub static GLOBAL_USE_COUNTER_MAP: rt::Global<MapI32UseCounterFeature> = rt::Global::zeroed();

pub static GLOBAL_USE_COUNTER_MAP_GUARD: rt::StaticGuard = rt::StaticGuard::new();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTestVtable {
    pub destroy: unsafe fn(*mut WasmUseCounterTest),
    pub delete: unsafe fn(*mut WasmUseCounterTest),
    pub set_up: unsafe fn(*mut WasmUseCounterTest),
    pub tear_down: unsafe fn(*mut WasmUseCounterTest),
    pub test_body: unsafe fn(*mut WasmUseCounterTest),
    pub setup: unsafe fn(*mut WasmUseCounterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_USE_COUNTER_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmUseCounterTestVtable>,
    rt::VTable<WithParamInterface<CompileType>>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: WasmUseCounterTestVtable {
                destroy: WasmUseCounterTest::destroy,
                delete: |p0| unsafe {
                    WasmUseCounterTest::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
                tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
                test_body: |p0| rt::pure_virtual(),
                setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(
                WasmUseCounterTest,
                base.base.base.base.base.base.base.base_with_param_interface
            ) as isize),
            type_info: std::ptr::null(),
            slots: WithParamInterface::<CompileType> {
                destroy: |p0| unsafe {
                    WasmUseCounterTest::destroy((p0 as *mut u8).sub(offset_of!(
                        WasmUseCounterTest,
                        base.base.base.base.base.base.base.base_with_param_interface
                    )) as *mut WasmUseCounterTest)
                },
                delete: |p0| unsafe {
                    WasmUseCounterTest::destroy((p0 as *mut u8).sub(offset_of!(
                        WasmUseCounterTest,
                        base.base.base.base.base.base.base.base_with_param_interface
                    )) as *mut WasmUseCounterTest);
                    rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                        WasmUseCounterTest,
                        base.base.base.base.base.base.base.base_with_param_interface
                    )) as *mut rt::c_void);
                },
                _of: std::marker::PhantomData,
            },
        },
    ));

pub unsafe fn print_compile_type(ret: *mut basic_string<i8>, compile_type: TestParamInfo<CompileType>) {
    match compile_type.param {
        CompileType::Sync => {
            <basic_string<i8>>::construct_with_s(ret, c"Sync".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        CompileType::Async => {
            <basic_string<i8>>::construct_with_s(ret, c"Async".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        CompileType::Streaming => {
            <basic_string<i8>>::construct_with_s(ret, c"Streaming".as_ptr(), rt::zeroed!(allocator<i8>));
        }
    }
}

pub unsafe fn gtest_compile_types_wasm_use_counter_test_eval_generate_name_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<CompileType>,
) {
    always_false();
    print_compile_type(ret, *info);
}

pub unsafe fn gtest_compile_types_wasm_use_counter_test_eval_generator_(ret: *mut ParamGenerator<CompileType>) {
    ValueArray_2::<CompileType>::to_compile_type_param_generator(
        ret,
        &values_5::<CompileType>(CompileType::Sync, CompileType::Async, CompileType::Streaming),
    );
}

pub static GTEST_COMPILE_TYPES_WASM_USE_COUNTER_TEST_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_compile_types_wasm_use_counter_test_dummy() {
    *GTEST_COMPILE_TYPES_WASM_USE_COUNTER_TEST_DUMMY.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfoVtable::<WasmUseCounterTest, CompileType>::add_test_suite_instantiation(
            ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_wasm_use_counter_test(
                UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"WasmUseCounterTest".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        97,
                    );
                    t_2.live()
                },
            ),
            {
                <basic_string<i8>>::construct_with_s(t_4.p(), c"CompileTypes".as_ptr(), rt::zeroed!(allocator<i8>));
                t_4.live()
            },
            Some(gtest_compile_types_wasm_use_counter_test_eval_generator_),
            Some(gtest_compile_types_wasm_use_counter_test_eval_generate_name_),
            c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
            97,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTestSimpleModuleTest {
    pub base: WasmUseCounterTest,
}

impl WasmUseCounterTestSimpleModuleTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmUseCounterTest::add_function(
            this as *mut WasmUseCounterTest,
            initializer_list::<u8> { __begin: &[EXPR_END as u8] as *const [u8; 1] as *const u8, __size: 1 },
        );
        WasmUseCounterTest::compile(this as *mut WasmUseCounterTest);
        WasmUseCounterTest::check_use_counters(
            this as *mut WasmUseCounterTest,
            InitializerListUseCounterFeature {
                __begin: &[pair::<UseCounterFeature, i32>::with_u1(UseCounterFeature::WasmModuleCompilation, 1)]
                    as *const [pair<UseCounterFeature, i32>; 1]
                    as *const pair<UseCounterFeature, i32>,
                __size: 1,
            },
        );
    }
}

pub static GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_registering_dummy() {
    *GTEST_REGISTERING_DUMMY.p() = WasmUseCounterTestSimpleModuleTest::add_to_registry();
}

impl WasmUseCounterTestSimpleModuleTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmUseCounterTest::destroy(this as *mut WasmUseCounterTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<WasmUseCounterTest, CompileType>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_wasm_use_counter_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"WasmUseCounterTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            99,
                        );
                        t_2.live()
                    },
                ),
                c"WasmUseCounterTest".as_ptr(),
                c"SimpleModule".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, CompileType>>())
                        as *mut TestMetaFactoryVtable<Self, CompileType>,
                    TestMetaFactoryVtable::<Self, CompileType>::new(),
                ) as *mut TestMetaFactoryBase<CompileType>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        99,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmUseCounterTest::construct(this as *mut WasmUseCounterTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_USE_COUNTER_TEST_SIMPLE_MODULE_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base.base.base.base.base_with_param_interface.vptr =
            &raw const WASM_USE_COUNTER_TEST_SIMPLE_MODULE_TEST_VTABLE.0.1.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTestSimpleModuleTestVtable {
    pub destroy: unsafe fn(*mut WasmUseCounterTestSimpleModuleTest),
    pub delete: unsafe fn(*mut WasmUseCounterTestSimpleModuleTest),
    pub set_up: unsafe fn(*mut WasmUseCounterTestSimpleModuleTest),
    pub tear_down: unsafe fn(*mut WasmUseCounterTestSimpleModuleTest),
    pub test_body: unsafe fn(*mut WasmUseCounterTestSimpleModuleTest),
    pub setup: unsafe fn(*mut WasmUseCounterTestSimpleModuleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_USE_COUNTER_TEST_SIMPLE_MODULE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmUseCounterTestSimpleModuleTestVtable>,
    rt::VTable<WithParamInterface<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmUseCounterTestSimpleModuleTestVtable {
            destroy: WasmUseCounterTestSimpleModuleTest::destroy,
            delete: |p0| unsafe {
                WasmUseCounterTestSimpleModuleTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmUseCounterTestSimpleModuleTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WasmUseCounterTestSimpleModuleTest,
            base.base.base.base.base.base.base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<CompileType> {
            destroy: |p0| unsafe {
                WasmUseCounterTestSimpleModuleTest::destroy((p0 as *mut u8).sub(offset_of!(
                    WasmUseCounterTestSimpleModuleTest,
                    base.base.base.base.base.base.base.base.base_with_param_interface
                ))
                    as *mut WasmUseCounterTestSimpleModuleTest)
            },
            delete: |p0| unsafe {
                WasmUseCounterTestSimpleModuleTest::destroy((p0 as *mut u8).sub(offset_of!(
                    WasmUseCounterTestSimpleModuleTest,
                    base.base.base.base.base.base.base.base.base_with_param_interface
                ))
                    as *mut WasmUseCounterTestSimpleModuleTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    WasmUseCounterTestSimpleModuleTest,
                    base.base.base.base.base.base.base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTestMemory64Test {
    pub base: WasmUseCounterTest,
}

impl WasmUseCounterTestMemory64Test {
    pub unsafe fn test_body(this: *mut Self) {
        WasmModuleBuilder::add_memory64_with_max_pages(
            WasmUseCounterTest::builder(this as *mut WasmUseCounterTest),
            1,
            1,
        );
        WasmUseCounterTest::add_function(
            this as *mut WasmUseCounterTest,
            initializer_list::<u8> { __begin: &[EXPR_END as u8] as *const [u8; 1] as *const u8, __size: 1 },
        );
        WasmUseCounterTest::compile(this as *mut WasmUseCounterTest);
        WasmUseCounterTest::check_use_counters(
            this as *mut WasmUseCounterTest,
            InitializerListUseCounterFeature {
                __begin: &[
                    pair::<UseCounterFeature, i32>::with_u1(UseCounterFeature::WasmModuleCompilation, 1),
                    pair::<UseCounterFeature, i32>::with_u1(UseCounterFeature::WasmMemory64, 1),
                ] as *const [pair<UseCounterFeature, i32>; 2]
                    as *const pair<UseCounterFeature, i32>,
                __size: 2,
            },
        );
    }
}

pub static WASM_USE_COUNTER_TEST_MEMORY64_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_wasm_use_counter_test_memory64_test_gtest_registering_dummy() {
    *WASM_USE_COUNTER_TEST_MEMORY64_TEST_GTEST_REGISTERING_DUMMY.p() =
        WasmUseCounterTestMemory64Test::add_to_registry();
}

impl WasmUseCounterTestMemory64Test {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmUseCounterTest::destroy(this as *mut WasmUseCounterTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<WasmUseCounterTest, CompileType>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_wasm_use_counter_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"WasmUseCounterTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            105,
                        );
                        t_2.live()
                    },
                ),
                c"WasmUseCounterTest".as_ptr(),
                c"Memory64".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, CompileType>>())
                        as *mut TestMetaFactoryVtable<Self, CompileType>,
                    TestMetaFactoryVtable::<Self, CompileType>::new(),
                ) as *mut TestMetaFactoryBase<CompileType>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        105,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmUseCounterTest::construct(this as *mut WasmUseCounterTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_USE_COUNTER_TEST_MEMORY64_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base.base.base.base.base_with_param_interface.vptr =
            &raw const WASM_USE_COUNTER_TEST_MEMORY64_TEST_VTABLE.0.1.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTestMemory64TestVtable {
    pub destroy: unsafe fn(*mut WasmUseCounterTestMemory64Test),
    pub delete: unsafe fn(*mut WasmUseCounterTestMemory64Test),
    pub set_up: unsafe fn(*mut WasmUseCounterTestMemory64Test),
    pub tear_down: unsafe fn(*mut WasmUseCounterTestMemory64Test),
    pub test_body: unsafe fn(*mut WasmUseCounterTestMemory64Test),
    pub setup: unsafe fn(*mut WasmUseCounterTestMemory64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_USE_COUNTER_TEST_MEMORY64_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmUseCounterTestMemory64TestVtable>,
    rt::VTable<WithParamInterface<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmUseCounterTestMemory64TestVtable {
            destroy: WasmUseCounterTestMemory64Test::destroy,
            delete: |p0| unsafe {
                WasmUseCounterTestMemory64Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmUseCounterTestMemory64Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WasmUseCounterTestMemory64Test,
            base.base.base.base.base.base.base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<CompileType> {
            destroy: |p0| unsafe {
                WasmUseCounterTestMemory64Test::destroy((p0 as *mut u8).sub(offset_of!(
                    WasmUseCounterTestMemory64Test,
                    base.base.base.base.base.base.base.base.base_with_param_interface
                )) as *mut WasmUseCounterTestMemory64Test)
            },
            delete: |p0| unsafe {
                WasmUseCounterTestMemory64Test::destroy((p0 as *mut u8).sub(offset_of!(
                    WasmUseCounterTestMemory64Test,
                    base.base.base.base.base.base.base.base.base_with_param_interface
                )) as *mut WasmUseCounterTestMemory64Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    WasmUseCounterTestMemory64Test,
                    base.base.base.base.base.base.base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTestMemory64TwiceTest {
    pub base: WasmUseCounterTest,
}

impl WasmUseCounterTestMemory64TwiceTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmModuleBuilder::add_memory64_with_max_pages(
            WasmUseCounterTest::builder(this as *mut WasmUseCounterTest),
            1,
            1,
        );
        WasmUseCounterTest::add_function(
            this as *mut WasmUseCounterTest,
            initializer_list::<u8> { __begin: &[EXPR_END as u8] as *const [u8; 1] as *const u8, __size: 1 },
        );
        WasmUseCounterTest::compile(this as *mut WasmUseCounterTest);
        WasmUseCounterTest::compile(this as *mut WasmUseCounterTest);
        WasmUseCounterTest::check_use_counters(
            this as *mut WasmUseCounterTest,
            InitializerListUseCounterFeature {
                __begin: &[
                    pair::<UseCounterFeature, i32>::with_u1(UseCounterFeature::WasmModuleCompilation, 2),
                    pair::<UseCounterFeature, i32>::with_u1(UseCounterFeature::WasmMemory64, 2),
                ] as *const [pair<UseCounterFeature, i32>; 2]
                    as *const pair<UseCounterFeature, i32>,
                __size: 2,
            },
        );
    }
}

pub static WASM_USE_COUNTER_TEST_MEMORY64_TWICE_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_wasm_use_counter_test_memory64_twice_test_gtest_registering_dummy() {
    *WASM_USE_COUNTER_TEST_MEMORY64_TWICE_TEST_GTEST_REGISTERING_DUMMY.p() =
        WasmUseCounterTestMemory64TwiceTest::add_to_registry();
}

impl WasmUseCounterTestMemory64TwiceTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmUseCounterTest::destroy(this as *mut WasmUseCounterTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<WasmUseCounterTest, CompileType>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_wasm_use_counter_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"WasmUseCounterTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            112,
                        );
                        t_2.live()
                    },
                ),
                c"WasmUseCounterTest".as_ptr(),
                c"Memory64_Twice".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, CompileType>>())
                        as *mut TestMetaFactoryVtable<Self, CompileType>,
                    TestMetaFactoryVtable::<Self, CompileType>::new(),
                ) as *mut TestMetaFactoryBase<CompileType>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        112,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmUseCounterTest::construct(this as *mut WasmUseCounterTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_USE_COUNTER_TEST_MEMORY64_TWICE_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base.base.base.base.base_with_param_interface.vptr =
            &raw const WASM_USE_COUNTER_TEST_MEMORY64_TWICE_TEST_VTABLE.0.1.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTestMemory64TwiceTestVtable {
    pub destroy: unsafe fn(*mut WasmUseCounterTestMemory64TwiceTest),
    pub delete: unsafe fn(*mut WasmUseCounterTestMemory64TwiceTest),
    pub set_up: unsafe fn(*mut WasmUseCounterTestMemory64TwiceTest),
    pub tear_down: unsafe fn(*mut WasmUseCounterTestMemory64TwiceTest),
    pub test_body: unsafe fn(*mut WasmUseCounterTestMemory64TwiceTest),
    pub setup: unsafe fn(*mut WasmUseCounterTestMemory64TwiceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_USE_COUNTER_TEST_MEMORY64_TWICE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmUseCounterTestMemory64TwiceTestVtable>,
    rt::VTable<WithParamInterface<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmUseCounterTestMemory64TwiceTestVtable {
            destroy: WasmUseCounterTestMemory64TwiceTest::destroy,
            delete: |p0| unsafe {
                WasmUseCounterTestMemory64TwiceTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmUseCounterTestMemory64TwiceTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WasmUseCounterTestMemory64TwiceTest,
            base.base.base.base.base.base.base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<CompileType> {
            destroy: |p0| unsafe {
                WasmUseCounterTestMemory64TwiceTest::destroy((p0 as *mut u8).sub(offset_of!(
                    WasmUseCounterTestMemory64TwiceTest,
                    base.base.base.base.base.base.base.base.base_with_param_interface
                ))
                    as *mut WasmUseCounterTestMemory64TwiceTest)
            },
            delete: |p0| unsafe {
                WasmUseCounterTestMemory64TwiceTest::destroy((p0 as *mut u8).sub(offset_of!(
                    WasmUseCounterTestMemory64TwiceTest,
                    base.base.base.base.base.base.base.base.base_with_param_interface
                ))
                    as *mut WasmUseCounterTestMemory64TwiceTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    WasmUseCounterTestMemory64TwiceTest,
                    base.base.base.base.base.base.base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTestMemory64AndRefTypesTest {
    pub base: WasmUseCounterTest,
}

impl WasmUseCounterTestMemory64AndRefTypesTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmModuleBuilder::add_memory64_with_max_pages(
            WasmUseCounterTest::builder(this as *mut WasmUseCounterTest),
            1,
            1,
        );
        WasmUseCounterTest::add_function(
            this as *mut WasmUseCounterTest,
            initializer_list::<u8> {
                __begin: &[EXPR_REF_NULL as u8, FUNC_REF_CODE, EXPR_DROP as u8, EXPR_END as u8] as *const [u8; 4]
                    as *const u8,
                __size: 4,
            },
        );
        WasmUseCounterTest::compile(this as *mut WasmUseCounterTest);
        WasmUseCounterTest::check_use_counters(
            this as *mut WasmUseCounterTest,
            InitializerListUseCounterFeature {
                __begin: &[
                    pair::<UseCounterFeature, i32>::with_u1(UseCounterFeature::WasmModuleCompilation, 1),
                    pair::<UseCounterFeature, i32>::with_u1(UseCounterFeature::WasmMemory64, 1),
                    pair::<UseCounterFeature, i32>::with_u1(UseCounterFeature::WasmRefTypes, 1),
                ] as *const [pair<UseCounterFeature, i32>; 3]
                    as *const pair<UseCounterFeature, i32>,
                __size: 3,
            },
        );
    }
}

pub static WASM_USE_COUNTER_TEST_MEMORY64_AND_REF_TYPES_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_wasm_use_counter_test_memory64_and_ref_types_test_gtest_registering_dummy() {
    *WASM_USE_COUNTER_TEST_MEMORY64_AND_REF_TYPES_TEST_GTEST_REGISTERING_DUMMY.p() =
        WasmUseCounterTestMemory64AndRefTypesTest::add_to_registry();
}

impl WasmUseCounterTestMemory64AndRefTypesTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmUseCounterTest::destroy(this as *mut WasmUseCounterTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<WasmUseCounterTest, CompileType>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_wasm_use_counter_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"WasmUseCounterTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            120,
                        );
                        t_2.live()
                    },
                ),
                c"WasmUseCounterTest".as_ptr(),
                c"Memory64AndRefTypes".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, CompileType>>())
                        as *mut TestMetaFactoryVtable<Self, CompileType>,
                    TestMetaFactoryVtable::<Self, CompileType>::new(),
                ) as *mut TestMetaFactoryBase<CompileType>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        120,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmUseCounterTest::construct(this as *mut WasmUseCounterTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_USE_COUNTER_TEST_MEMORY64_AND_REF_TYPES_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base.base.base.base.base_with_param_interface.vptr =
            &raw const WASM_USE_COUNTER_TEST_MEMORY64_AND_REF_TYPES_TEST_VTABLE.0.1.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTestMemory64AndRefTypesTestVtable {
    pub destroy: unsafe fn(*mut WasmUseCounterTestMemory64AndRefTypesTest),
    pub delete: unsafe fn(*mut WasmUseCounterTestMemory64AndRefTypesTest),
    pub set_up: unsafe fn(*mut WasmUseCounterTestMemory64AndRefTypesTest),
    pub tear_down: unsafe fn(*mut WasmUseCounterTestMemory64AndRefTypesTest),
    pub test_body: unsafe fn(*mut WasmUseCounterTestMemory64AndRefTypesTest),
    pub setup: unsafe fn(*mut WasmUseCounterTestMemory64AndRefTypesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_USE_COUNTER_TEST_MEMORY64_AND_REF_TYPES_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmUseCounterTestMemory64AndRefTypesTestVtable>,
    rt::VTable<WithParamInterface<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmUseCounterTestMemory64AndRefTypesTestVtable {
            destroy: WasmUseCounterTestMemory64AndRefTypesTest::destroy,
            delete: |p0| unsafe {
                WasmUseCounterTestMemory64AndRefTypesTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmUseCounterTestMemory64AndRefTypesTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WasmUseCounterTestMemory64AndRefTypesTest,
            base.base.base.base.base.base.base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<CompileType> {
            destroy: |p0| unsafe {
                WasmUseCounterTestMemory64AndRefTypesTest::destroy((p0 as *mut u8).sub(offset_of!(
                    WasmUseCounterTestMemory64AndRefTypesTest,
                    base.base.base.base.base.base.base.base.base_with_param_interface
                ))
                    as *mut WasmUseCounterTestMemory64AndRefTypesTest)
            },
            delete: |p0| unsafe {
                WasmUseCounterTestMemory64AndRefTypesTest::destroy((p0 as *mut u8).sub(offset_of!(
                    WasmUseCounterTestMemory64AndRefTypesTest,
                    base.base.base.base.base.base.base.base.base_with_param_interface
                ))
                    as *mut WasmUseCounterTestMemory64AndRefTypesTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    WasmUseCounterTestMemory64AndRefTypesTest,
                    base.base.base.base.base.base.base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTestRefTestTest {
    pub base: WasmUseCounterTest,
}

impl WasmUseCounterTestRefTestTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut type_builder = StructTypeBaseBuilderImplStructTypeZone::new(
            WithZoneMixin::<WithInternalIsolateMixinCompileType>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinCompileType>,
            ),
            1,
            false,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        StructTypeBaseBuilderImplStructTypeZone::add_field(&raw mut type_builder, WASM_I32.to_value_type(), true, 0);
        let type_idx = WasmModuleBuilder::add_struct_type(
            WasmUseCounterTest::builder(this as *mut WasmUseCounterTest),
            StructTypeBaseBuilderImplStructTypeZone::build(&raw mut type_builder, ComputeOffsets::ComputeOffsets),
            true,
            NO_SUPER_TYPE,
        );
        let mut reps: [ValueType; 2] = [WASM_I32.to_value_type(), WASM_ANY_REF.base.to_value_type()];
        let sig = Signature::<ValueType>::new(1, 1, &raw mut reps as *const ValueType);
        WasmUseCounterTest::add_function_function_sig(
            this as *mut WasmUseCounterTest,
            &raw const sig,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    0,
                    GC_PREFIX as u8,
                    EXPR_REF_TEST as u8,
                    to_byte(type_idx.base.index as i32),
                    EXPR_END as u8,
                ] as *const [u8; 6] as *const u8,
                __size: 6,
            },
        );
        WasmUseCounterTest::compile(this as *mut WasmUseCounterTest);
        WasmUseCounterTest::check_use_counters(
            this as *mut WasmUseCounterTest,
            InitializerListUseCounterFeature {
                __begin: &[
                    pair::<UseCounterFeature, i32>::with_u1(UseCounterFeature::WasmModuleCompilation, 1),
                    pair::<UseCounterFeature, i32>::with_u1(UseCounterFeature::WasmGC, 1),
                ] as *const [pair<UseCounterFeature, i32>; 2]
                    as *const pair<UseCounterFeature, i32>,
                __size: 2,
            },
        );
    }
}

pub static WASM_USE_COUNTER_TEST_REF_TEST_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_wasm_use_counter_test_ref_test_test_gtest_registering_dummy() {
    *WASM_USE_COUNTER_TEST_REF_TEST_TEST_GTEST_REGISTERING_DUMMY.p() = WasmUseCounterTestRefTestTest::add_to_registry();
}

impl WasmUseCounterTestRefTestTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmUseCounterTest::destroy(this as *mut WasmUseCounterTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<WasmUseCounterTest, CompileType>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_wasm_use_counter_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"WasmUseCounterTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            129,
                        );
                        t_2.live()
                    },
                ),
                c"WasmUseCounterTest".as_ptr(),
                c"RefTest".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, CompileType>>())
                        as *mut TestMetaFactoryVtable<Self, CompileType>,
                    TestMetaFactoryVtable::<Self, CompileType>::new(),
                ) as *mut TestMetaFactoryBase<CompileType>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        129,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmUseCounterTest::construct(this as *mut WasmUseCounterTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_USE_COUNTER_TEST_REF_TEST_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base.base.base.base.base_with_param_interface.vptr =
            &raw const WASM_USE_COUNTER_TEST_REF_TEST_TEST_VTABLE.0.1.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTestRefTestTestVtable {
    pub destroy: unsafe fn(*mut WasmUseCounterTestRefTestTest),
    pub delete: unsafe fn(*mut WasmUseCounterTestRefTestTest),
    pub set_up: unsafe fn(*mut WasmUseCounterTestRefTestTest),
    pub tear_down: unsafe fn(*mut WasmUseCounterTestRefTestTest),
    pub test_body: unsafe fn(*mut WasmUseCounterTestRefTestTest),
    pub setup: unsafe fn(*mut WasmUseCounterTestRefTestTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_USE_COUNTER_TEST_REF_TEST_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmUseCounterTestRefTestTestVtable>,
    rt::VTable<WithParamInterface<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmUseCounterTestRefTestTestVtable {
            destroy: WasmUseCounterTestRefTestTest::destroy,
            delete: |p0| unsafe {
                WasmUseCounterTestRefTestTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmUseCounterTestRefTestTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WasmUseCounterTestRefTestTest,
            base.base.base.base.base.base.base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<CompileType> {
            destroy: |p0| unsafe {
                WasmUseCounterTestRefTestTest::destroy((p0 as *mut u8).sub(offset_of!(
                    WasmUseCounterTestRefTestTest,
                    base.base.base.base.base.base.base.base.base_with_param_interface
                )) as *mut WasmUseCounterTestRefTestTest)
            },
            delete: |p0| unsafe {
                WasmUseCounterTestRefTestTest::destroy((p0 as *mut u8).sub(offset_of!(
                    WasmUseCounterTestRefTestTest,
                    base.base.base.base.base.base.base.base.base_with_param_interface
                )) as *mut WasmUseCounterTestRefTestTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    WasmUseCounterTestRefTestTest,
                    base.base.base.base.base.base.base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTestStructNewTest {
    pub base: WasmUseCounterTest,
}

impl WasmUseCounterTestStructNewTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut type_builder = StructTypeBaseBuilderImplStructTypeZone::new(
            WithZoneMixin::<WithInternalIsolateMixinCompileType>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinCompileType>,
            ),
            1,
            false,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        StructTypeBaseBuilderImplStructTypeZone::add_field(&raw mut type_builder, WASM_I32.to_value_type(), true, 0);
        let type_idx = WasmModuleBuilder::add_struct_type(
            WasmUseCounterTest::builder(this as *mut WasmUseCounterTest),
            StructTypeBaseBuilderImplStructTypeZone::build(&raw mut type_builder, ComputeOffsets::ComputeOffsets),
            true,
            NO_SUPER_TYPE,
        );
        let struct_heap_type = HeapType::index(
            type_idx,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
            RefTypeKind::Struct,
            Exactness::AnySubtype,
        );
        let struct_ref = ValueType::ref_(struct_heap_type);
        let mut reps: [ValueType; 1] = [struct_ref];
        let sig = Signature::<ValueType>::new(1, 0, &raw mut reps as *const ValueType);
        WasmUseCounterTest::add_function_function_sig(
            this as *mut WasmUseCounterTest,
            &raw const sig,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_I32_CONST as u8,
                    (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                    GC_PREFIX as u8,
                    EXPR_STRUCT_NEW as u8,
                    to_byte(type_idx.base.index as i32),
                    EXPR_END as u8,
                ] as *const [u8; 10] as *const u8,
                __size: 10,
            },
        );
        WasmUseCounterTest::compile(this as *mut WasmUseCounterTest);
        WasmUseCounterTest::check_use_counters(
            this as *mut WasmUseCounterTest,
            InitializerListUseCounterFeature {
                __begin: &[
                    pair::<UseCounterFeature, i32>::with_u1(UseCounterFeature::WasmModuleCompilation, 1),
                    pair::<UseCounterFeature, i32>::with_u1(UseCounterFeature::WasmGC, 1),
                    pair::<UseCounterFeature, i32>::with_u1(UseCounterFeature::WasmGCAllocation, 1),
                ] as *const [pair<UseCounterFeature, i32>; 3]
                    as *const pair<UseCounterFeature, i32>,
                __size: 3,
            },
        );
    }
}

pub static WASM_USE_COUNTER_TEST_STRUCT_NEW_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_wasm_use_counter_test_struct_new_test_gtest_registering_dummy() {
    *WASM_USE_COUNTER_TEST_STRUCT_NEW_TEST_GTEST_REGISTERING_DUMMY.p() =
        WasmUseCounterTestStructNewTest::add_to_registry();
}

impl WasmUseCounterTestStructNewTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmUseCounterTest::destroy(this as *mut WasmUseCounterTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<WasmUseCounterTest, CompileType>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_wasm_use_counter_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"WasmUseCounterTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            142,
                        );
                        t_2.live()
                    },
                ),
                c"WasmUseCounterTest".as_ptr(),
                c"StructNew".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, CompileType>>())
                        as *mut TestMetaFactoryVtable<Self, CompileType>,
                    TestMetaFactoryVtable::<Self, CompileType>::new(),
                ) as *mut TestMetaFactoryBase<CompileType>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        142,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmUseCounterTest::construct(this as *mut WasmUseCounterTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_USE_COUNTER_TEST_STRUCT_NEW_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base.base.base.base.base_with_param_interface.vptr =
            &raw const WASM_USE_COUNTER_TEST_STRUCT_NEW_TEST_VTABLE.0.1.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTestStructNewTestVtable {
    pub destroy: unsafe fn(*mut WasmUseCounterTestStructNewTest),
    pub delete: unsafe fn(*mut WasmUseCounterTestStructNewTest),
    pub set_up: unsafe fn(*mut WasmUseCounterTestStructNewTest),
    pub tear_down: unsafe fn(*mut WasmUseCounterTestStructNewTest),
    pub test_body: unsafe fn(*mut WasmUseCounterTestStructNewTest),
    pub setup: unsafe fn(*mut WasmUseCounterTestStructNewTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_USE_COUNTER_TEST_STRUCT_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmUseCounterTestStructNewTestVtable>,
    rt::VTable<WithParamInterface<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmUseCounterTestStructNewTestVtable {
            destroy: WasmUseCounterTestStructNewTest::destroy,
            delete: |p0| unsafe {
                WasmUseCounterTestStructNewTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmUseCounterTestStructNewTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WasmUseCounterTestStructNewTest,
            base.base.base.base.base.base.base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<CompileType> {
            destroy: |p0| unsafe {
                WasmUseCounterTestStructNewTest::destroy((p0 as *mut u8).sub(offset_of!(
                    WasmUseCounterTestStructNewTest,
                    base.base.base.base.base.base.base.base.base_with_param_interface
                )) as *mut WasmUseCounterTestStructNewTest)
            },
            delete: |p0| unsafe {
                WasmUseCounterTestStructNewTest::destroy((p0 as *mut u8).sub(offset_of!(
                    WasmUseCounterTestStructNewTest,
                    base.base.base.base.base.base.base.base.base_with_param_interface
                )) as *mut WasmUseCounterTestStructNewTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    WasmUseCounterTestStructNewTest,
                    base.base.base.base.base.base.base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));
