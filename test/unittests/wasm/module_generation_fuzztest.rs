// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/module-generation-fuzztest.cc

use crate::include::v8_internal::KB;
use crate::include::v8_isolate::Isolate;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::types::span::Span;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{begin_const, end_const};
use crate::lib::memory::{Delete, allocator};
use crate::lib::optional::OptionalU8DictionaryEntry;
use crate::lib::string::string;
use crate::lib::tuple::{TupleI32I32U8, TupleI32I32U8Allocator};
use crate::lib::vector::vector;
use crate::src::base::enum_set::CpuFeatureSet;
use crate::src::base::lazy_instance::Construct;
use crate::src::base::platform::platform::Stack;
use crate::src::base::vector::{ConstVector, vector_of_2};
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::wasm::fuzzing::random_module_generation::{
    ExportData, WasmModuleGenerationOption, WasmModuleGenerationOptions, generate_random_wasm_module,
    generate_wasm_module_for_revec,
};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::fuzzer_common::{
    enable_experimental_wasm_features, sync_compile_and_execute_against_reference,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::domain_core::arbitrary_bool;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::fuzztest::src::fuzztest::domain_core;
use crate::third_party::fuzztest::src::fuzztest::domain_core::arbitrary;
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapter, GoogleTestFixtureAdapterVtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::AggregateOfImplU8SequenceContainerOfImplBool;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{ArbitraryImpl, ArbitraryImplBool};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    ContainerOfImplBaseU8, SequenceContainerOfImplU8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::TypedDomainConcept;
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixtureVtable};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBaseU8, DefaultRegistrationBaseU8Allocator, Registration, RegistrationDefaultRegistrationBase,
    RegistrationI32RegistrationWithDomainsBase, RegistrationWithDomainsBase, RegistrationWithSeedsBase,
    get_registration_with_fixture,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::ContainerDictionary;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestSetupShouldBeSpelledSetUp};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGenerationTest {
    pub base_fixture: TestWithContext,
    pub allocator: AccountingAllocator,
    pub zone: Zone,
    pub base_instantiation_type: PerFuzzTestFixture,
}

impl ModuleGenerationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *((this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture) =
            PerFuzzTestFixture::new();
        Self::construct_base(this, MODULE_GENERATION_TEST_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapter::<TestWithContext>::construct_base(
            this as *mut GoogleTestFixtureAdapter<TestWithContext>,
            vtt.add(1),
        );
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"ModuleGenerationTest".as_ptr());
        // Centipede has a default stack limit of 128kB. Thus also lower V8's stack
        // limit so something even smaller, so we catch stack overflows before
        // Centipede terminates the process.
        Isolate::set_stack_limit(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Stack::get_stack_start().to_usize().wrapping_sub((100 * KB) as usize),
        );
        // Enable GC, required by `reset_type_canonicalizer`.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).expose_gc, true);
        // Random module generation mixed the old and new EH proposal; allow that
        // generally.
        // Note that for libfuzzer fuzzers this is implied by `--fuzzing`, but for
        // now we are more selective here and only enable this one flag.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_allow_mixed_eh_for_testing, true);
        enable_experimental_wasm_features(TestWithIsolate::isolate(this as *const TestWithIsolate));
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ModuleGenerationTestVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, MODULE_GENERATION_TEST_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::destroy(
            (this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        Zone::destroy(&raw mut (*this).zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
        GoogleTestFixtureAdapter::<TestWithContext>::destroy_base(
            this as *mut GoogleTestFixtureAdapter<TestWithContext>,
            vtt.add(1),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGenerationTestVtable {
    pub destroy: unsafe fn(*mut ModuleGenerationTest),
    pub delete: unsafe fn(*mut ModuleGenerationTest),
    pub set_up: unsafe fn(*mut ModuleGenerationTest),
    pub tear_down: unsafe fn(*mut ModuleGenerationTest),
    pub test_body: unsafe fn(*mut ModuleGenerationTest),
    pub setup: unsafe fn(*mut ModuleGenerationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MODULE_GENERATION_TEST_VTABLE: rt::Const<(
    rt::VTableOf<ModuleGenerationTestVtable, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(ModuleGenerationTest, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ModuleGenerationTestVtable {
            destroy: ModuleGenerationTest::destroy,
            delete: |p0| unsafe {
                ModuleGenerationTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::set_up(
                    p0 as *mut GoogleTestFixtureAdapter<TestWithContext>,
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::tear_down(
                    p0 as *mut GoogleTestFixtureAdapter<TestWithContext>,
                )
            },
            test_body: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::test_body(
                    p0 as *mut GoogleTestFixtureAdapter<TestWithContext>,
                )
            },
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(ModuleGenerationTest, base_instantiation_type) as isize),
            -(offset_of!(ModuleGenerationTest, base_instantiation_type) as isize),
            -(offset_of!(ModuleGenerationTest, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(ModuleGenerationTest, base_instantiation_type) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                ModuleGenerationTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(ModuleGenerationTest, base_instantiation_type))
                        as *mut ModuleGenerationTest,
                )
            },
            delete: |p0| unsafe {
                ModuleGenerationTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(ModuleGenerationTest, base_instantiation_type))
                        as *mut ModuleGenerationTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(ModuleGenerationTest, base_instantiation_type)) as *mut rt::c_void
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::set_up(
                    (p0 as *mut u8).sub(184) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::tear_down(
                    (p0 as *mut u8).sub(184) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
        },
    },
));

static MODULE_GENERATION_TEST_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable<TestWithContext>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [184],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapterVtable::<TestWithContext> {
            destroy: GoogleTestFixtureAdapter::<TestWithContext>::destroy,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: GoogleTestFixtureAdapter::<TestWithContext>::set_up,
            tear_down: GoogleTestFixtureAdapter::<TestWithContext>::tear_down,
            test_body: GoogleTestFixtureAdapter::<TestWithContext>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [-184, -184, -184],
        offset_to_top: -184,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::destroy(
                    (p0 as *mut u8).sub(184) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::destroy(
                    (p0 as *mut u8).sub(184) as *mut GoogleTestFixtureAdapter<TestWithContext>
                );
                rt::operator_delete((p0 as *mut u8).sub(184) as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::set_up(
                    (p0 as *mut u8).sub(184) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::tear_down(
                    (p0 as *mut u8).sub(184) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
        },
    },
));
pub static MODULE_GENERATION_TEST_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    rt::table!(MODULE_GENERATION_TEST_VTABLE),
    rt::table!(MODULE_GENERATION_TEST_VTT_TABLES),
    rt::table!(MODULE_GENERATION_TEST_VTT_TABLES, 1),
    rt::table!(MODULE_GENERATION_TEST_VTABLE, 1),
]);

rt::forward!(ModuleGenerationTest as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(ModuleGenerationTest as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ModuleGenerationTest {
    /// The different fuzztest targets.
    pub unsafe fn test_mvp(this: *mut Self, tier_mask: i32, debug_mask: i32, input: *const vector<u8, allocator<u8>>) {
        Self::test(this, WasmModuleGenerationOptions::mvp(), tier_mask, debug_mask, input, true);
    }

    pub unsafe fn test_simd(
        this: *mut Self,
        tier_mask: i32,
        debug_mask: i32,
        input: *const vector<u8, allocator<u8>>,
        allow_avx: bool,
    ) {
        Self::test(this, WasmModuleGenerationOptions::simd(), tier_mask, debug_mask, input, allow_avx);
    }

    pub unsafe fn test_gc(this: *mut Self, tier_mask: i32, debug_mask: i32, input: *const vector<u8, allocator<u8>>) {
        Self::test(this, WasmModuleGenerationOptions::wasm_gc(), tier_mask, debug_mask, input, true);
    }

    pub unsafe fn test_revec(
        this: *mut Self,
        tier_mask: i32,
        debug_mask: i32,
        input: *const vector<u8, allocator<u8>>,
    ) {
        // Set the tier mask to deterministically test a combination of Liftoff and
        // Turbofan.
        rt::object!(
            tier_mask_scope =
                FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tier_mask_for_testing, tier_mask)
        );
        // Generate debug code for some Liftoff functions.
        rt::object!(
            debug_mask_scope =
                FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_debug_mask_for_testing, debug_mask)
        );
        Zone::reset(&raw mut (*this).zone);
        // V8 unittests run on some bots that disable SIMD support. Check that
        // SIMD is supported before generating a module for revec to avoid failing
        // validation.
        if !CpuFeatures::supports_simd128() {
            return;
        }
        let wire_bytes = generate_wasm_module_for_revec(
            &raw mut (*this).zone,
            vector_of_2::<*const vector<u8, allocator<u8>>, ConstVector<u8>, *const u8, vector<u8, allocator<u8>>>(
                input,
            ),
        )
        .to_u8_vector();
        let require_valid = true;
        sync_compile_and_execute_against_reference(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            wire_bytes,
            require_valid,
        );
    }

    pub unsafe fn test_all(this: *mut Self, tier_mask: i32, debug_mask: i32, input: *const vector<u8, allocator<u8>>) {
        Self::test(this, WasmModuleGenerationOptions::all(), tier_mask, debug_mask, input, true);
    }

    pub unsafe fn test(
        this: *mut Self,
        mut options: WasmModuleGenerationOptions,
        tier_mask: i32,
        debug_mask: i32,
        input: *const vector<u8, allocator<u8>>,
        allow_avx: bool,
    ) {
        let disable_avx = !allow_avx && CpuFeatures::is_supported(CpuFeature::AVX);
        // !AVX implies !AVX2 and !FMA3.
        let avx_features = CpuFeatureSet { bits: 608, _of: std::marker::PhantomData };
        if disable_avx {
            CpuFeatures::set_unsupported_cpu_feature_set(avx_features);
        }
        // Set the tier mask to deterministically test a combination of Liftoff and
        // Turbofan.
        rt::object!(
            tier_mask_scope =
                FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tier_mask_for_testing, tier_mask)
        );
        // Generate debug code for some Liftoff functions.
        rt::object!(
            debug_mask_scope =
                FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_debug_mask_for_testing, debug_mask)
        );
        // Do not generate SIMD if the CPU does not support SIMD.
        if options.generate_simd() && !CpuFeatures::supports_simd128() {
            options = WasmModuleGenerationOptions::new(options.base.sub_2(WasmModuleGenerationOption::GenerateSIMD));
        }
        Zone::reset(&raw mut (*this).zone);
        let wire_bytes = generate_random_wasm_module(
            &raw mut (*this).zone,
            options,
            vector_of_2::<*const vector<u8, allocator<u8>>, ConstVector<u8>, *const u8, vector<u8, allocator<u8>>>(
                input,
            ),
            std::ptr::null_mut::<vector<ExportData, allocator<ExportData>>>(),
            std::ptr::null_mut::<vector<ExportData, allocator<ExportData>>>(),
        )
        .to_u8_vector();
        let require_valid = true;
        sync_compile_and_execute_against_reference(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            wire_bytes,
            require_valid,
        );
        if disable_avx {
            CpuFeatures::set_supported_cpu_feature_set(avx_features);
        }
    }
}

#[inline]
pub unsafe fn tier_mask_domain(ret: *mut ArbitraryImpl<i32>) { arbitrary::<i32>(ret); }

#[inline]
pub unsafe fn debug_mask_domain(ret: *mut ArbitraryImpl<i32>) { arbitrary::<i32>(ret); }

#[inline]
pub unsafe fn wire_bytes_domain(ret: *mut SequenceContainerOfImplU8) {
    {
        rt::temp!(t, ArbitraryImpl<u8>);
        rt::temp!(t_2, SequenceContainerOfImplU8);
        domain_core::vector_of_2::<
            u8,
            ArbitraryImpl<u8>,
            vector<u8, allocator<u8>>,
            ContainerDictionary<vector<u8, allocator<u8>>>,
            OptionalU8DictionaryEntry,
        >(t_2.p(), {
            arbitrary::<u8>(t.p());
            t.live()
        });
        SequenceContainerOfImplU8::construct_copy(
            ret,
            ContainerOfImplBaseU8::with_max_size(
                ContainerOfImplBaseU8::with_min_size(t_2.live() as *mut ContainerOfImplBaseU8, 1)
                    as *mut ContainerOfImplBaseU8,
                512,
            ),
        );
    }
}

pub unsafe fn simd_seeds(ret: *mut vector<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>) {
    let vector_from_cstr = SimdSeedsClosure { _empty: 0 };
    // Regression test for https://crbug.com/469286969.
    rt::scoped!(
        TupleI32I32U8Allocator,
        regress_469286969 = {
            rt::temp!(t, vector<u8, allocator<u8>>);
            SimdSeedsClosure::call(t.p(), &raw const vector_from_cstr, rt::literal(b"F\xa8\xa8\xa8\xa8\xa8\xa8\xa8\xe8\xa8\xe1\xa8\x1f\x1f\x1f\xe7\x83\xe7\xe7\xe7\xe7\xe7\xe7\xe7\xe7\xe7\xe7\xe7\xe7\xa8N\x1f\x1fu\x1f\x1f\xa8\xa8\xbe\xbe\xbe\xbe\xa8\0"));
            TupleI32I32U8Allocator::with_4_u_i32(1, 0, t.live(), &mut false)
        }
    );
    *ret = {
        vector::<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>::from_initializer_list_initializer_list_2(
            initializer_list::<TupleI32I32U8Allocator>::of(
                &rt::scoped([TupleI32I32U8Allocator::new_copy(&raw const regress_469286969)]).0,
            ),
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdSeedsClosure {
    pub _empty: u8,
}

impl SimdSeedsClosure {
    #[inline]
    pub unsafe fn call(ret: *mut vector<u8, allocator<u8>>, this: *const Self, str_: *const [i8; 44]) {
        *ret = vector::<u8, allocator<u8>>::with_first_first_5::<*const i8>(
            begin_const::<i8, 44>(str_),
            end_const::<i8, 44>(str_).sub(1),
        );
    }
}

pub static FUZZTEST_REG_MODULE_GENERATION_TEST_TEST_ALL: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_module_generation_test_test_all() {
    _ = {
        rt::temp!(t, string);
        rt::temp!(t_6, string);
        rt::temp!(t_7, string);
        rt::temp!(t_2, RegistrationDefaultRegistrationBase<ModuleGenerationTest, rt::MemberFn, DefaultRegistrationBaseU8Allocator>);
        rt::temp!(t_3, ArbitraryImpl<i32>);
        rt::temp!(t_4, ArbitraryImpl<i32>);
        rt::temp!(t_5, SequenceContainerOfImplU8);
        rt::temp!(t_8, Registration<ModuleGenerationTest, rt::MemberFn, RegistrationWithDomainsBase<TupleI32I32U8>>);
        *RegistrationToken::assign::<
            ModuleGenerationTest,
            RegistrationWithDomainsBase<TupleI32I32U8>,
            TupleI32I32U8,
            unsafe fn(*mut TupleI32I32U8, *mut TypedDomainConcept<TupleI32I32U8>, BitGenRef),
            unsafe fn(*mut TupleI32I32U8, *const TypedDomainConcept<TupleI32I32U8>, *const CopyableAny),
            ArbitraryImpl<i32>,
            ArbitraryImpl<i32>,
            SequenceContainerOfImplU8,
            i32,
            i32,
            vector<u8, allocator<u8>>,
            (),
            (),
        >(&mut RegistrationToken { _empty: 0 }, {
            RegistrationDefaultRegistrationBase::<ModuleGenerationTest, rt::MemberFn, DefaultRegistrationBaseU8Allocator>::with_domains_move_i32(t_8.p(), {
                get_registration_with_fixture::<ModuleGenerationTest, DefaultRegistrationBaseU8Allocator>(t_2.p(), {
                    *t.p() = string::with_s(c"ModuleGenerationTest".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                }, {
                    *t_6.p() = string::with_s(c"TestAll".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, {
                    *t_7.p() = string::with_s(c"../../test/unittests/wasm/module-generation-fuzztest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_7.live()
                }, 157, rt::MemberFn::new(ModuleGenerationTest::test_all as unsafe fn(*mut ModuleGenerationTest, i32, i32, *const vector<u8, allocator<u8>>)));
                t_2.live()
            }, {
                tier_mask_domain(t_3.p());
                t_3.live()
            }, {
                debug_mask_domain(t_4.p());
                t_4.live()
            }, {
                wire_bytes_domain(t_5.p());
                t_5.live()
            });
            t_8.live()
        })
    };
}

pub static FUZZTEST_REG_MODULE_GENERATION_TEST_TEST_SIMD: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_module_generation_test_test_simd() {
    _ = {
        rt::temp!(t, string);
        rt::temp!(t_9, string);
        rt::temp!(t_10, string);
        rt::temp!(t_3, RegistrationDefaultRegistrationBase<ModuleGenerationTest, rt::MemberFn, DefaultRegistrationBaseU8>);
        rt::temp!(t_4, ArbitraryImpl<i32>);
        rt::temp!(t_5, ArbitraryImpl<i32>);
        rt::temp!(t_6, SequenceContainerOfImplU8);
        rt::temp!(t_7, ArbitraryImplBool);
        rt::temp!(t_2, Registration<ModuleGenerationTest, rt::MemberFn, RegistrationWithDomainsBase<TupleI32I32U8Allocator>>);
        rt::temp!(t_8, vector<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>);
        rt::temp!(t_11, RegistrationI32RegistrationWithDomainsBase);
        *RegistrationToken::assign::<
            ModuleGenerationTest,
            RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleI32I32U8Allocator>>,
            TupleI32I32U8Allocator,
            unsafe fn(*mut TupleI32I32U8Allocator, *mut TypedDomainConcept<TupleI32I32U8Allocator>, BitGenRef),
            unsafe fn(
                *mut TupleI32I32U8Allocator,
                *const TypedDomainConcept<TupleI32I32U8Allocator>,
                *const CopyableAny,
            ),
            ArbitraryImpl<i32>,
            ArbitraryImpl<i32>,
            SequenceContainerOfImplU8,
            ArbitraryImplBool,
            i32,
            i32,
            vector<u8, allocator<u8>>,
            bool,
        >(&mut RegistrationToken { _empty: 0 }, {
            Registration::<ModuleGenerationTest, rt::MemberFn, RegistrationWithDomainsBase<TupleI32I32U8Allocator>>::with_seeds::<unsafe fn(*mut TupleI32I32U8Allocator, *mut TypedDomainConcept<TupleI32I32U8Allocator>, BitGenRef), unsafe fn(*mut TupleI32I32U8Allocator, *const TypedDomainConcept<TupleI32I32U8Allocator>, *const CopyableAny), ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8, ArbitraryImplBool, i32, i32, vector<u8, allocator<u8>>, bool, AggregateOfImplU8SequenceContainerOfImplBool, 0>(t_11.p(), {
                RegistrationDefaultRegistrationBase::<ModuleGenerationTest, rt::MemberFn, DefaultRegistrationBaseU8>::with_domains_move(t_2.p(), {
                    get_registration_with_fixture::<ModuleGenerationTest, DefaultRegistrationBaseU8>(t_3.p(), {
                        *t.p() = string::with_s(c"ModuleGenerationTest".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }, {
                        *t_9.p() = string::with_s(c"TestSimd".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_9.live()
                    }, {
                        *t_10.p() = string::with_s(c"../../test/unittests/wasm/module-generation-fuzztest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_10.live()
                    }, 160, rt::MemberFn::new(ModuleGenerationTest::test_simd as unsafe fn(*mut ModuleGenerationTest, i32, i32, *const vector<u8, allocator<u8>>, bool)));
                    t_3.live()
                }, {
                    tier_mask_domain(t_4.p());
                    t_4.live()
                }, {
                    debug_mask_domain(t_5.p());
                    t_5.live()
                }, {
                    wire_bytes_domain(t_6.p());
                    t_6.live()
                }, {
                    arbitrary_bool(t_7.p());
                    t_7.live()
                });
                t_2.live()
            }, <Span<TupleI32I32U8Allocator>>::from_vector({
                simd_seeds(t_8.p());
                t_8.live()
            }));
            t_11.live()
        })
    };
}

pub static FUZZTEST_REG_MODULE_GENERATION_TEST_TEST_GC: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_module_generation_test_test_gc() {
    _ = {
        rt::temp!(t, string);
        rt::temp!(t_6, string);
        rt::temp!(t_7, string);
        rt::temp!(t_2, RegistrationDefaultRegistrationBase<ModuleGenerationTest, rt::MemberFn, DefaultRegistrationBaseU8Allocator>);
        rt::temp!(t_3, ArbitraryImpl<i32>);
        rt::temp!(t_4, ArbitraryImpl<i32>);
        rt::temp!(t_5, SequenceContainerOfImplU8);
        rt::temp!(t_8, Registration<ModuleGenerationTest, rt::MemberFn, RegistrationWithDomainsBase<TupleI32I32U8>>);
        *RegistrationToken::assign::<
            ModuleGenerationTest,
            RegistrationWithDomainsBase<TupleI32I32U8>,
            TupleI32I32U8,
            unsafe fn(*mut TupleI32I32U8, *mut TypedDomainConcept<TupleI32I32U8>, BitGenRef),
            unsafe fn(*mut TupleI32I32U8, *const TypedDomainConcept<TupleI32I32U8>, *const CopyableAny),
            ArbitraryImpl<i32>,
            ArbitraryImpl<i32>,
            SequenceContainerOfImplU8,
            i32,
            i32,
            vector<u8, allocator<u8>>,
            (),
            (),
        >(&mut RegistrationToken { _empty: 0 }, {
            RegistrationDefaultRegistrationBase::<ModuleGenerationTest, rt::MemberFn, DefaultRegistrationBaseU8Allocator>::with_domains_move_i32(t_8.p(), {
                get_registration_with_fixture::<ModuleGenerationTest, DefaultRegistrationBaseU8Allocator>(t_2.p(), {
                    *t.p() = string::with_s(c"ModuleGenerationTest".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                }, {
                    *t_6.p() = string::with_s(c"TestGC".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, {
                    *t_7.p() = string::with_s(c"../../test/unittests/wasm/module-generation-fuzztest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_7.live()
                }, 165, rt::MemberFn::new(ModuleGenerationTest::test_gc as unsafe fn(*mut ModuleGenerationTest, i32, i32, *const vector<u8, allocator<u8>>)));
                t_2.live()
            }, {
                tier_mask_domain(t_3.p());
                t_3.live()
            }, {
                debug_mask_domain(t_4.p());
                t_4.live()
            }, {
                wire_bytes_domain(t_5.p());
                t_5.live()
            });
            t_8.live()
        })
    };
}

pub static FUZZTEST_REG_MODULE_GENERATION_TEST_TEST_MVP: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_module_generation_test_test_mvp() {
    _ = {
        rt::temp!(t, string);
        rt::temp!(t_6, string);
        rt::temp!(t_7, string);
        rt::temp!(t_2, RegistrationDefaultRegistrationBase<ModuleGenerationTest, rt::MemberFn, DefaultRegistrationBaseU8Allocator>);
        rt::temp!(t_3, ArbitraryImpl<i32>);
        rt::temp!(t_4, ArbitraryImpl<i32>);
        rt::temp!(t_5, SequenceContainerOfImplU8);
        rt::temp!(t_8, Registration<ModuleGenerationTest, rt::MemberFn, RegistrationWithDomainsBase<TupleI32I32U8>>);
        *RegistrationToken::assign::<
            ModuleGenerationTest,
            RegistrationWithDomainsBase<TupleI32I32U8>,
            TupleI32I32U8,
            unsafe fn(*mut TupleI32I32U8, *mut TypedDomainConcept<TupleI32I32U8>, BitGenRef),
            unsafe fn(*mut TupleI32I32U8, *const TypedDomainConcept<TupleI32I32U8>, *const CopyableAny),
            ArbitraryImpl<i32>,
            ArbitraryImpl<i32>,
            SequenceContainerOfImplU8,
            i32,
            i32,
            vector<u8, allocator<u8>>,
            (),
            (),
        >(&mut RegistrationToken { _empty: 0 }, {
            RegistrationDefaultRegistrationBase::<ModuleGenerationTest, rt::MemberFn, DefaultRegistrationBaseU8Allocator>::with_domains_move_i32(t_8.p(), {
                get_registration_with_fixture::<ModuleGenerationTest, DefaultRegistrationBaseU8Allocator>(t_2.p(), {
                    *t.p() = string::with_s(c"ModuleGenerationTest".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                }, {
                    *t_6.p() = string::with_s(c"TestMVP".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, {
                    *t_7.p() = string::with_s(c"../../test/unittests/wasm/module-generation-fuzztest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_7.live()
                }, 168, rt::MemberFn::new(ModuleGenerationTest::test_mvp as unsafe fn(*mut ModuleGenerationTest, i32, i32, *const vector<u8, allocator<u8>>)));
                t_2.live()
            }, {
                tier_mask_domain(t_3.p());
                t_3.live()
            }, {
                debug_mask_domain(t_4.p());
                t_4.live()
            }, {
                wire_bytes_domain(t_5.p());
                t_5.live()
            });
            t_8.live()
        })
    };
}

pub static FUZZTEST_REG_MODULE_GENERATION_TEST_TEST_REVEC: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_module_generation_test_test_revec() {
    _ = {
        rt::temp!(t, string);
        rt::temp!(t_6, string);
        rt::temp!(t_7, string);
        rt::temp!(t_2, RegistrationDefaultRegistrationBase<ModuleGenerationTest, rt::MemberFn, DefaultRegistrationBaseU8Allocator>);
        rt::temp!(t_3, ArbitraryImpl<i32>);
        rt::temp!(t_4, ArbitraryImpl<i32>);
        rt::temp!(t_5, SequenceContainerOfImplU8);
        rt::temp!(t_8, Registration<ModuleGenerationTest, rt::MemberFn, RegistrationWithDomainsBase<TupleI32I32U8>>);
        *RegistrationToken::assign::<
            ModuleGenerationTest,
            RegistrationWithDomainsBase<TupleI32I32U8>,
            TupleI32I32U8,
            unsafe fn(*mut TupleI32I32U8, *mut TypedDomainConcept<TupleI32I32U8>, BitGenRef),
            unsafe fn(*mut TupleI32I32U8, *const TypedDomainConcept<TupleI32I32U8>, *const CopyableAny),
            ArbitraryImpl<i32>,
            ArbitraryImpl<i32>,
            SequenceContainerOfImplU8,
            i32,
            i32,
            vector<u8, allocator<u8>>,
            (),
            (),
        >(&mut RegistrationToken { _empty: 0 }, {
            RegistrationDefaultRegistrationBase::<ModuleGenerationTest, rt::MemberFn, DefaultRegistrationBaseU8Allocator>::with_domains_move_i32(t_8.p(), {
                get_registration_with_fixture::<ModuleGenerationTest, DefaultRegistrationBaseU8Allocator>(t_2.p(), {
                    *t.p() = string::with_s(c"ModuleGenerationTest".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                }, {
                    *t_6.p() = string::with_s(c"TestRevec".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, {
                    *t_7.p() = string::with_s(c"../../test/unittests/wasm/module-generation-fuzztest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_7.live()
                }, 171, rt::MemberFn::new(ModuleGenerationTest::test_revec as unsafe fn(*mut ModuleGenerationTest, i32, i32, *const vector<u8, allocator<u8>>)));
                t_2.live()
            }, {
                tier_mask_domain(t_3.p());
                t_3.live()
            }, {
                debug_mask_domain(t_4.p());
                t_4.live()
            }, {
                wire_bytes_domain(t_5.p());
                t_5.live()
            });
            t_8.live()
        })
    };
}
