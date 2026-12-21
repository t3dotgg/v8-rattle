// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/module-generation-fuzztest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_internal::KB;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::types::span::Span;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{begin, end};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::tuple::{TupleI32I32U8, TupleI32I32U8Allocator};
use crate::lib::vector::vector;
use crate::src::base::enum_set::CpuFeatureSet;
use crate::src::base::platform::platform::Stack;
use crate::src::base::vector::vector_of_vector_2;
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::wasm::fuzzing::random_module_generation::{
    WasmModuleGenerationOption, WasmModuleGenerationOptions, generate_random_wasm_module,
    generate_wasm_module_for_revec,
};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::fuzzer_common::{
    enable_experimental_wasm_features, sync_compile_and_execute_against_reference,
};
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::fuzztest::src::fuzztest::domain_core::{arbitrary, arbitrary_bool, vector_of_u8};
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
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestSetupShouldBeSpelledSetUp};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGenerationTest {
    pub base_fixture: TestWithContext,
    pub allocator: AccountingAllocator,
    pub zone: Zone,
    pub base_instantiation_type: PerFuzzTestFixture,
}

rt::derives!(ModuleGenerationTest, base_fixture: TestWithContext);

impl ModuleGenerationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<u8>().add(offset_of!(Self, base_instantiation_type)).cast::<PerFuzzTestFixture>().m() =
            PerFuzzTestFixture::new();
        self.construct_base(MODULE_GENERATION_TEST_VTT.p().cast());
    }

    #[inline]
    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.p().cast::<GoogleTestFixtureAdapter<TestWithContext>>().construct_base(vtt.add(1));
        *self.p().cast::<Ptr<rt::Table>>().m() = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.allocator.construct();
        self.zone.construct(self.allocator.p(), c"ModuleGenerationTest".p());
        // Centipede has a default stack limit of 128kB. Thus also lower V8's stack
        // limit so something even smaller, so we catch stack overflows before
        // Centipede terminates the process.
        TestWithIsolate::isolate(self)
            .set_stack_limit(Stack::get_stack_start().to_usize().wrapping_sub((100 * KB) as usize));
        // Enable GC, required by `reset_type_canonicalizer`.
        V8_FLAGS.expose_gc.set(true);
        // Random module generation mixed the old and new EH proposal; allow that
        // generally.
        // Note that for libfuzzer fuzzers this is implied by `--fuzzing`, but for
        // now we are more selective here and only enable this one flag.
        V8_FLAGS.wasm_allow_mixed_eh_for_testing.set(true);
        enable_experimental_wasm_features(TestWithIsolate::isolate(self));
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ModuleGenerationTestVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(MODULE_GENERATION_TEST_VTT.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base_instantiation_type)).cast::<PerFuzzTestFixture>().destroy();
    }

    #[inline]
    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        *self.p().cast::<Ptr<rt::Table>>().m() = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.zone.destroy();
        self.allocator.destroy();
        self.p().cast::<GoogleTestFixtureAdapter<TestWithContext>>().destroy_base(vtt.add(1));
    }

    pub unsafe fn test_mvp_plain(p0: *mut Self, p1: i32, p2: i32, p3: *const vector<u8, allocator<u8>>) {
        (*p0).test_mvp(p1, p2, Ptr::new(p3))
    }

    pub unsafe fn test_simd_plain(p0: *mut Self, p1: i32, p2: i32, p3: *const vector<u8, allocator<u8>>, p4: bool) {
        (*p0).test_simd(p1, p2, Ptr::new(p3), p4)
    }

    pub unsafe fn test_gc_plain(p0: *mut Self, p1: i32, p2: i32, p3: *const vector<u8, allocator<u8>>) {
        (*p0).test_gc(p1, p2, Ptr::new(p3))
    }

    pub unsafe fn test_revec_plain(p0: *mut Self, p1: i32, p2: i32, p3: *const vector<u8, allocator<u8>>) {
        (*p0).test_revec(p1, p2, Ptr::new(p3))
    }

    pub unsafe fn test_all_plain(p0: *mut Self, p1: i32, p2: i32, p3: *const vector<u8, allocator<u8>>) {
        (*p0).test_all(p1, p2, Ptr::new(p3))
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
        type_info: ptr::null(),
        slots: ModuleGenerationTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithContext>).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithContext>).tear_down() },
            test_body: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithContext>).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(ModuleGenerationTest, base_instantiation_type) as isize),
            -(offset_of!(ModuleGenerationTest, base_instantiation_type) as isize),
            -(offset_of!(ModuleGenerationTest, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(ModuleGenerationTest, base_instantiation_type) as isize),
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ModuleGenerationTest, base_instantiation_type))
                    .cast::<ModuleGenerationTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ModuleGenerationTest, base_instantiation_type))
                    .cast::<ModuleGenerationTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(ModuleGenerationTest, base_instantiation_type))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(184).cast::<GoogleTestFixtureAdapter<TestWithContext>>().set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(184).cast::<GoogleTestFixtureAdapter<TestWithContext>>().tear_down()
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
        type_info: ptr::null(),
        slots: GoogleTestFixtureAdapterVtable::<TestWithContext> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { (*p0).set_up() },
            tear_down: |p0| unsafe { (*p0).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTableOf {
        offsets: [-184, -184, -184],
        offset_to_top: -184,
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(184).cast::<GoogleTestFixtureAdapter<TestWithContext>>().destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(184).cast::<GoogleTestFixtureAdapter<TestWithContext>>().destroy();
                rt::operator_delete(Ptr::new(p0 as *mut u8).sub(184).cast::<rt::c_void>());
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(184).cast::<GoogleTestFixtureAdapter<TestWithContext>>().set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(184).cast::<GoogleTestFixtureAdapter<TestWithContext>>().tear_down()
            },
        },
    },
));
pub static MODULE_GENERATION_TEST_VTT: rt::Const<[Ptr<rt::Table>; 4]> = rt::Const::new([
    Ptr::new(rt::table!(MODULE_GENERATION_TEST_VTABLE)),
    Ptr::new(rt::table!(MODULE_GENERATION_TEST_VTT_TABLES)),
    Ptr::new(rt::table!(MODULE_GENERATION_TEST_VTT_TABLES, 1)),
    Ptr::new(rt::table!(MODULE_GENERATION_TEST_VTABLE, 1)),
]);

impl ModuleGenerationTest {
    /// The different fuzztest targets.
    pub unsafe fn test_mvp(&self, tier_mask: i32, debug_mask: i32, input: Ptr<vector<u8, allocator<u8>>>) {
        self.test(WasmModuleGenerationOptions::mvp(), tier_mask, debug_mask, input, true);
    }

    pub unsafe fn test_simd(
        &self,
        tier_mask: i32,
        debug_mask: i32,
        input: Ptr<vector<u8, allocator<u8>>>,
        allow_avx: bool,
    ) {
        self.test(WasmModuleGenerationOptions::simd(), tier_mask, debug_mask, input, allow_avx);
    }

    pub unsafe fn test_gc(&self, tier_mask: i32, debug_mask: i32, input: Ptr<vector<u8, allocator<u8>>>) {
        self.test(WasmModuleGenerationOptions::wasm_gc(), tier_mask, debug_mask, input, true);
    }

    pub unsafe fn test_revec(&self, tier_mask: i32, debug_mask: i32, input: Ptr<vector<u8, allocator<u8>>>) {
        // Set the tier mask to deterministically test a combination of Liftoff and
        // Turbofan.
        rt::object!(
            tier_mask_scope = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tier_mask_for_testing.p(), tier_mask)
        );
        // Generate debug code for some Liftoff functions.
        rt::object!(
            debug_mask_scope = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_debug_mask_for_testing.p(), debug_mask)
        );
        self.zone.reset();
        // V8 unittests run on some bots that disable SIMD support. Check that
        // SIMD is supported before generating a module for revec to avoid failing
        // validation.
        if !CpuFeatures::supports_simd128() {
            return;
        }
        let wire_bytes = generate_wasm_module_for_revec(self.zone.p(), vector_of_vector_2(input)).to_vector();
        let require_valid = true;
        sync_compile_and_execute_against_reference(TestWithIsolate::isolate(self), wire_bytes, require_valid);
    }

    pub unsafe fn test_all(&self, tier_mask: i32, debug_mask: i32, input: Ptr<vector<u8, allocator<u8>>>) {
        self.test(WasmModuleGenerationOptions::all(), tier_mask, debug_mask, input, true);
    }

    pub unsafe fn test(
        &self,
        mut options: WasmModuleGenerationOptions,
        tier_mask: i32,
        debug_mask: i32,
        input: Ptr<vector<u8, allocator<u8>>>,
        allow_avx: bool,
    ) {
        let disable_avx = !allow_avx && CpuFeatures::is_supported(CpuFeature::AVX);
        // !AVX implies !AVX2 and !FMA3.
        let avx_features = CpuFeatureSet { bits: 608, _of: PhantomData };
        if disable_avx {
            CpuFeatures::set_unsupported_cpu_feature_set(avx_features);
        }
        // Set the tier mask to deterministically test a combination of Liftoff and
        // Turbofan.
        rt::object!(
            tier_mask_scope = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tier_mask_for_testing.p(), tier_mask)
        );
        // Generate debug code for some Liftoff functions.
        rt::object!(
            debug_mask_scope = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_debug_mask_for_testing.p(), debug_mask)
        );
        // Do not generate SIMD if the CPU does not support SIMD.
        if options.generate_simd() && !CpuFeatures::supports_simd128() {
            options = WasmModuleGenerationOptions::new(options.sub_2(WasmModuleGenerationOption::GenerateSIMD));
        }
        self.zone.reset();
        let wire_bytes =
            generate_random_wasm_module(self.zone.p(), options, vector_of_vector_2(input), Ptr::null(), Ptr::null())
                .to_vector();
        let require_valid = true;
        sync_compile_and_execute_against_reference(TestWithIsolate::isolate(self), wire_bytes, require_valid);
        if disable_avx {
            CpuFeatures::set_supported_cpu_feature_set(avx_features);
        }
    }
}

#[inline]
pub unsafe fn tier_mask_domain(ret: Ptr<ArbitraryImpl<i32>>) { arbitrary(ret); }

#[inline]
pub unsafe fn debug_mask_domain(ret: Ptr<ArbitraryImpl<i32>>) { arbitrary(ret); }

#[inline]
pub unsafe fn wire_bytes_domain(ret: Ptr<SequenceContainerOfImplU8>) {
    rt::object!(ArbitraryImpl<u8>, t = arbitrary::<u8>());
    rt::object!(SequenceContainerOfImplU8, t_2 = vector_of_u8(t));
    ret.construct_copy(ContainerOfImplBaseU8::with_max_size(&*ContainerOfImplBaseU8::with_min_size(&*t_2, 1), 512));
}

pub unsafe fn simd_seeds(ret: Ptr<vector<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>>) {
    let vector_from_cstr = SimdSeedsClosure { _empty: 0 };
    // Regression test for https://crbug.com/469286969.
    rt::scoped!(
        TupleI32I32U8Allocator,
        regress_469286969 = {
            rt::object!(vector<u8, allocator<u8>>, t = vector_from_cstr.call(Ptr::new(rt::literal(b"F\xa8\xa8\xa8\xa8\xa8\xa8\xa8\xe8\xa8\xe1\xa8\x1f\x1f\x1f\xe7\x83\xe7\xe7\xe7\xe7\xe7\xe7\xe7\xe7\xe7\xe7\xe7\xe7\xa8N\x1f\x1fu\x1f\x1f\xa8\xa8\xbe\xbe\xbe\xbe\xa8\0"))));
            TupleI32I32U8Allocator::with_4_values_0_i32(1, 0, t, Ptr::to(&mut false))
        }
    );
    *ret.m() = {
        vector::from_initializer_list_initializer_list(initializer_list::<TupleI32I32U8Allocator>::of(
            &rt::scoped([TupleI32I32U8Allocator::new_copy(regress_469286969.p())]).0,
        ))
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdSeedsClosure {
    pub _empty: u8,
}

impl SimdSeedsClosure {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<vector<u8, allocator<u8>>>, str_: Ptr<[i8; 44]>) {
        *ret.m() = vector::with_first_first_3(begin(str_), end(str_).sub(1));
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
        *Ptr::to(&mut RegistrationToken { _empty: 0 }).assign::<RegistrationWithDomainsBase<TupleI32I32U8>, ModuleGenerationTest, TupleI32I32U8, ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8, i32, i32, vector<u8, allocator<u8>>, (), (), unsafe fn(*mut TupleI32I32U8, *mut TypedDomainConcept<TupleI32I32U8>, BitGenRef), unsafe fn(*mut TupleI32I32U8, *const TypedDomainConcept<TupleI32I32U8>, *const CopyableAny), _, _>({
            *t.p().m() = string::with_value(c"ModuleGenerationTest".p(), rt::zeroed!(allocator<i8>));
            let a = t.live();
            *t_6.p().m() = string::with_value(c"TestAll".p(), rt::zeroed!(allocator<i8>));
            let a_2 = t_6.live();
            *t_7.p().m() = string::with_value(c"../../test/unittests/wasm/module-generation-fuzztest.cc".p(), rt::zeroed!(allocator<i8>));
            get_registration_with_fixture::<ModuleGenerationTest, DefaultRegistrationBaseU8Allocator>(t_2.p(), a, a_2, t_7.live(), 157, rt::MemberFn::new(ModuleGenerationTest::test_all_plain as unsafe fn(*mut ModuleGenerationTest, i32, i32, *const vector<u8, allocator<u8>>)));
            t_2.live().with_domains_move(t_8.p(), {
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
        *Ptr::to(&mut RegistrationToken { _empty: 0 }).assign::<RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleI32I32U8Allocator>>, ModuleGenerationTest, TupleI32I32U8Allocator, ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8, ArbitraryImplBool, i32, i32, vector<u8, allocator<u8>>, bool, vector<u8, allocator<u8>>, bool, unsafe fn(*mut TupleI32I32U8Allocator, *mut TypedDomainConcept<TupleI32I32U8Allocator>, BitGenRef), unsafe fn(*mut TupleI32I32U8Allocator, *const TypedDomainConcept<TupleI32I32U8Allocator>, *const CopyableAny)>({
            *t.p().m() = string::with_value(c"ModuleGenerationTest".p(), rt::zeroed!(allocator<i8>));
            let a = t.live();
            *t_9.p().m() = string::with_value(c"TestSimd".p(), rt::zeroed!(allocator<i8>));
            let a_2 = t_9.live();
            *t_10.p().m() = string::with_value(c"../../test/unittests/wasm/module-generation-fuzztest.cc".p(), rt::zeroed!(allocator<i8>));
            get_registration_with_fixture::<ModuleGenerationTest, DefaultRegistrationBaseU8>(t_3.p(), a, a_2, t_10.live(), 160, rt::MemberFn::new(ModuleGenerationTest::test_simd_plain as unsafe fn(*mut ModuleGenerationTest, i32, i32, *const vector<u8, allocator<u8>>, bool)));
            t_3.live().with_domains_move(t_2.p(), {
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
            t_2.live().with_seeds::<ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8, ArbitraryImplBool, i32, i32, vector<u8, allocator<u8>>, bool, vector<u8, allocator<u8>>, bool, unsafe fn(*mut TupleI32I32U8Allocator, *mut TypedDomainConcept<TupleI32I32U8Allocator>, BitGenRef), unsafe fn(*mut TupleI32I32U8Allocator, *const TypedDomainConcept<TupleI32I32U8Allocator>, *const CopyableAny), AggregateOfImplU8SequenceContainerOfImplBool, 0>(t_11.p(), Span::<TupleI32I32U8Allocator>::from_vector({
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
        *Ptr::to(&mut RegistrationToken { _empty: 0 }).assign::<RegistrationWithDomainsBase<TupleI32I32U8>, ModuleGenerationTest, TupleI32I32U8, ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8, i32, i32, vector<u8, allocator<u8>>, (), (), unsafe fn(*mut TupleI32I32U8, *mut TypedDomainConcept<TupleI32I32U8>, BitGenRef), unsafe fn(*mut TupleI32I32U8, *const TypedDomainConcept<TupleI32I32U8>, *const CopyableAny), _, _>({
            *t.p().m() = string::with_value(c"ModuleGenerationTest".p(), rt::zeroed!(allocator<i8>));
            let a = t.live();
            *t_6.p().m() = string::with_value(c"TestGC".p(), rt::zeroed!(allocator<i8>));
            let a_2 = t_6.live();
            *t_7.p().m() = string::with_value(c"../../test/unittests/wasm/module-generation-fuzztest.cc".p(), rt::zeroed!(allocator<i8>));
            get_registration_with_fixture::<ModuleGenerationTest, DefaultRegistrationBaseU8Allocator>(t_2.p(), a, a_2, t_7.live(), 165, rt::MemberFn::new(ModuleGenerationTest::test_gc_plain as unsafe fn(*mut ModuleGenerationTest, i32, i32, *const vector<u8, allocator<u8>>)));
            t_2.live().with_domains_move(t_8.p(), {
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
        *Ptr::to(&mut RegistrationToken { _empty: 0 }).assign::<RegistrationWithDomainsBase<TupleI32I32U8>, ModuleGenerationTest, TupleI32I32U8, ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8, i32, i32, vector<u8, allocator<u8>>, (), (), unsafe fn(*mut TupleI32I32U8, *mut TypedDomainConcept<TupleI32I32U8>, BitGenRef), unsafe fn(*mut TupleI32I32U8, *const TypedDomainConcept<TupleI32I32U8>, *const CopyableAny), _, _>({
            *t.p().m() = string::with_value(c"ModuleGenerationTest".p(), rt::zeroed!(allocator<i8>));
            let a = t.live();
            *t_6.p().m() = string::with_value(c"TestMVP".p(), rt::zeroed!(allocator<i8>));
            let a_2 = t_6.live();
            *t_7.p().m() = string::with_value(c"../../test/unittests/wasm/module-generation-fuzztest.cc".p(), rt::zeroed!(allocator<i8>));
            get_registration_with_fixture::<ModuleGenerationTest, DefaultRegistrationBaseU8Allocator>(t_2.p(), a, a_2, t_7.live(), 168, rt::MemberFn::new(ModuleGenerationTest::test_mvp_plain as unsafe fn(*mut ModuleGenerationTest, i32, i32, *const vector<u8, allocator<u8>>)));
            t_2.live().with_domains_move(t_8.p(), {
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
        *Ptr::to(&mut RegistrationToken { _empty: 0 }).assign::<RegistrationWithDomainsBase<TupleI32I32U8>, ModuleGenerationTest, TupleI32I32U8, ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8, i32, i32, vector<u8, allocator<u8>>, (), (), unsafe fn(*mut TupleI32I32U8, *mut TypedDomainConcept<TupleI32I32U8>, BitGenRef), unsafe fn(*mut TupleI32I32U8, *const TypedDomainConcept<TupleI32I32U8>, *const CopyableAny), _, _>({
            *t.p().m() = string::with_value(c"ModuleGenerationTest".p(), rt::zeroed!(allocator<i8>));
            let a = t.live();
            *t_6.p().m() = string::with_value(c"TestRevec".p(), rt::zeroed!(allocator<i8>));
            let a_2 = t_6.live();
            *t_7.p().m() = string::with_value(c"../../test/unittests/wasm/module-generation-fuzztest.cc".p(), rt::zeroed!(allocator<i8>));
            get_registration_with_fixture::<ModuleGenerationTest, DefaultRegistrationBaseU8Allocator>(t_2.p(), a, a_2, t_7.live(), 171, rt::MemberFn::new(ModuleGenerationTest::test_revec_plain as unsafe fn(*mut ModuleGenerationTest, i32, i32, *const vector<u8, allocator<u8>>)));
            t_2.live().with_domains_move(t_8.p(), {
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
