// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/lazy-instance.h

use crate::include::v8_platform::{PageAllocator, TracingController};
use crate::lib::__functional::operations::less_string_view;
use crate::lib::__memory::unique_ptr::unique_ptr_SourcePositionTable;
use crate::lib::__vector::vector::vector_HeapBase_ptr;
use crate::lib::initializer_list::initializer_list_string_view;
use crate::lib::map::WasmCompileControlsMap;
use crate::lib::set::set_string_view;
use crate::src::base::lazy_instance::{
    DefaultConstructTrait, LazyInstanceImpl_0828, LazyInstanceImpl_1469, LazyInstanceImpl_2e52, LazyInstanceImpl_3948,
    LazyInstanceImpl_5e58, LazyInstanceImpl_7b35, LazyInstanceImpl_82f4, LazyInstanceImpl_8e6d,
    LazyInstanceImpl_AvailableLocales_56a3, LazyInstanceImpl_CalendarCache_b747, LazyInstanceImpl_DateFormatCache_9311,
    LazyInstanceImpl_ICStats_713d, LazyInstanceImpl_PatternItems_025c, LazyInstanceImpl_Pattern_09c6,
    LazyInstanceImpl_Pattern_37b9, LazyInstanceImpl_Pattern_64a7, LazyInstanceImpl_Pattern_6f6d,
    LazyInstanceImpl_Pattern_931b, LazyInstanceImpl_UnitFactory_8ed1, LazyInstanceImpl_ae3c, LazyInstanceImpl_cbaa,
    LazyRecursiveMutex, LeakyObject, StaticallyAllocatedInstanceTrait, ThreadSafeInitOnceTrait,
};
use crate::src::base::platform::mutex::RecursiveMutex;
use crate::src::base::virtual_address_space::VirtualAddressSpace;
use crate::src::codegen::register_configuration::ArchDefaultRegisterConfiguration;
use crate::src::compiler::common_operator::CommonOperatorGlobalCache;
use crate::src::compiler::js_operator::JSOperatorGlobalCache;
use crate::src::compiler::machine_operator::MachineOperatorGlobalCache;
use crate::src::compiler::simplified_operator::SimplifiedOperatorGlobalCache;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::diagnostics::basic_block_profiler::{BasicBlockProfiler, BuiltinsCallGraph};
use crate::src::diagnostics::x64::disasm_x64::InstructionTable;
use crate::src::execution::futex_emulation::FutexWaitList;
use crate::src::heap::code_range::CodeRangeAddressHint;
use crate::src::heap::cppgc_internal::caged_heap::CagedHeap;
use crate::src::heap::cppgc_internal::write_barrier::YoungGenerationEnabler;
use crate::src::ic::ic_stats::ICStats;
use crate::src::libsampler::sampler::SamplerManager;
use crate::src::logging::code_events::LogEventListener_CodeTag;
use crate::src::objects::backing_store::GlobalBackingStoreRegistryImpl;
use crate::src::objects::intl_objects::{Intl_AvailableLocales, Intl_SkipResourceCheck, ResourceAvailableCurrencies};
use crate::src::objects::js_collator::CollatorAvailableLocales;
use crate::src::objects::js_date_time_format::{
    CalendarCache, DateFormatCache, DateTimePatternGeneratorCache, H11Trait, H12Trait, H23Trait, H24Trait,
    HDefaultTrait, Pattern, PatternItems, SpecialTimeZoneMap,
};
use crate::src::objects::js_display_names::CheckCalendar;
use crate::src::objects::js_list_format::CheckListPattern;
use crate::src::objects::js_number_format::{CheckNumberElements, UnitFactory};
use crate::src::objects::js_plural_rules::PluralRulesAvailableLocales;
use crate::src::profiler::cpu_profiler::CpuProfilersManager;
use crate::src::profiler::profile_generator::{CodeEntry, CodeEntry_CodeType, LineAndColumn};
use crate::src::regexp::regexp_bytecode_peephole::BytecodePeepholeSequences;
use crate::src::runtime::runtime_test::__RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener;
use crate::src::sandbox::sandbox::Sandbox;
use crate::src::utils::allocation::PageAllocatorInitializer;
use crate::src::wasm::wasm_code_pointer_table::WasmCodePointerTable;
use crate::src::wasm::wasm_tracing::WasmTracesForTesting;

impl StaticallyAllocatedInstanceTrait<vector_HeapBase_ptr> {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_7eab(storage: *mut [i8; 24]) {
        DefaultConstructTrait::<vector_HeapBase_ptr>::base_Construct_void_ptr_91406(storage as *mut rt::c_void);
    }
}

impl StaticallyAllocatedInstanceTrait<RecursiveMutex> {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_55e4(storage: *mut [i8; 16]) {
        DefaultConstructTrait::<RecursiveMutex>::base_Construct_void_ptr_bc344(storage as *mut rt::c_void);
    }
}

impl StaticallyAllocatedInstanceTrait<ResourceAvailableCurrencies> {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_59b2(storage: *mut [i8; 24]) {
        DefaultConstructTrait::<ResourceAvailableCurrencies>::base_Construct_void_ptr_79958(storage as *mut rt::c_void);
    }
}

impl StaticallyAllocatedInstanceTrait<CalendarCache> {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_3b4a(storage: *mut [i8; 312]) {
        DefaultConstructTrait::<CalendarCache>::base_Construct_void_ptr_75f58(storage as *mut rt::c_void);
    }
}

impl StaticallyAllocatedInstanceTrait<CollatorAvailableLocales> {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_771c(storage: *mut [i8; 32]) {
        DefaultConstructTrait::<CollatorAvailableLocales>::base_Construct_void_ptr_b0242(storage as *mut rt::c_void);
    }
}

impl StaticallyAllocatedInstanceTrait<DateFormatCache> {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_7e9c(storage: *mut [i8; 312]) {
        DefaultConstructTrait::<DateFormatCache>::base_Construct_void_ptr_8c559(storage as *mut rt::c_void);
    }
}

impl StaticallyAllocatedInstanceTrait<DateTimePatternGeneratorCache> {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_8298(storage: *mut [i8; 312]) {
        DefaultConstructTrait::<DateTimePatternGeneratorCache>::base_Construct_void_ptr_26e54(
            storage as *mut rt::c_void,
        );
    }
}

impl StaticallyAllocatedInstanceTrait<Pattern> {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_H11Trait(storage: *mut [i8; 32]) {
        H11Trait::Construct(storage as *mut rt::c_void);
    }

    #[inline]
    pub unsafe fn InitStorageUsingTrait_H12Trait(storage: *mut [i8; 32]) {
        H12Trait::Construct(storage as *mut rt::c_void);
    }

    #[inline]
    pub unsafe fn InitStorageUsingTrait_H23Trait(storage: *mut [i8; 32]) {
        H23Trait::Construct(storage as *mut rt::c_void);
    }

    #[inline]
    pub unsafe fn InitStorageUsingTrait_H24Trait(storage: *mut [i8; 32]) {
        H24Trait::Construct(storage as *mut rt::c_void);
    }

    #[inline]
    pub unsafe fn InitStorageUsingTrait_HDefaultTrait(storage: *mut [i8; 32]) {
        HDefaultTrait::Construct(storage as *mut rt::c_void);
    }
}

impl StaticallyAllocatedInstanceTrait<PatternItems> {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_bdd9(storage: *mut [i8; 32]) {
        DefaultConstructTrait::<PatternItems>::base_Construct_void_ptr_427cd(storage as *mut rt::c_void);
    }
}

impl StaticallyAllocatedInstanceTrait<PluralRulesAvailableLocales> {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_06b4(storage: *mut [i8; 24]) {
        DefaultConstructTrait::<PluralRulesAvailableLocales>::base_Construct_void_ptr_4c8fa(storage as *mut rt::c_void);
    }
}

impl StaticallyAllocatedInstanceTrait<SpecialTimeZoneMap> {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_bb6a(storage: *mut [i8; 24]) {
        DefaultConstructTrait::<SpecialTimeZoneMap>::base_Construct_void_ptr_93afd(storage as *mut rt::c_void);
    }
}

impl StaticallyAllocatedInstanceTrait<UnitFactory> {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_7379(storage: *mut [i8; 32]) {
        DefaultConstructTrait::<UnitFactory>::base_Construct_void_ptr_3380b(storage as *mut rt::c_void);
    }
}

impl StaticallyAllocatedInstanceTrait<ICStats> {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_DefaultConstructTrait_ICStats(storage: *mut [i8; 128]) {
        DefaultConstructTrait::<ICStats>::base_Construct_void_ptr_19e4c(storage as *mut rt::c_void);
    }
}

impl StaticallyAllocatedInstanceTrait<Intl_AvailableLocales<CheckCalendar>> {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_9890(storage: *mut [i8; 24]) {
        DefaultConstructTrait::<Intl_AvailableLocales<CheckCalendar>>::base_Construct_void_ptr_a086a(
            storage as *mut rt::c_void,
        );
    }
}

impl StaticallyAllocatedInstanceTrait<Intl_AvailableLocales<crate::src::objects::intl_objects::CheckCalendar>> {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_c20b(storage: *mut [i8; 24]) {
        DefaultConstructTrait::<Intl_AvailableLocales<crate::src::objects::intl_objects::CheckCalendar>>::base_Construct_void_ptr_5f7c5(storage as *mut rt::c_void);
    }
}

impl StaticallyAllocatedInstanceTrait<Intl_AvailableLocales<CheckListPattern>> {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_e234(storage: *mut [i8; 24]) {
        DefaultConstructTrait::<Intl_AvailableLocales<CheckListPattern>>::base_Construct_void_ptr_7f1a1(
            storage as *mut rt::c_void,
        );
    }
}

impl StaticallyAllocatedInstanceTrait<Intl_AvailableLocales<CheckNumberElements>> {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_f765(storage: *mut [i8; 24]) {
        DefaultConstructTrait::<Intl_AvailableLocales<CheckNumberElements>>::base_Construct_void_ptr_f909f(
            storage as *mut rt::c_void,
        );
    }
}

impl StaticallyAllocatedInstanceTrait<Intl_AvailableLocales<Intl_SkipResourceCheck>> {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_4400(storage: *mut [i8; 24]) {
        DefaultConstructTrait::<Intl_AvailableLocales<Intl_SkipResourceCheck>>::base_Construct_void_ptr_681e5(
            storage as *mut rt::c_void,
        );
    }
}

impl DefaultConstructTrait<vector_HeapBase_ptr> {
    // Constructs the provided object which was already allocated.
    #[inline]
    pub unsafe fn base_Construct_void_ptr_91406(allocated_ptr: *mut rt::c_void) {
        rt::new_at(allocated_ptr as *mut vector_HeapBase_ptr, vector_HeapBase_ptr::new());
    }
}

impl DefaultConstructTrait<RecursiveMutex> {
    #[inline]
    pub unsafe fn base_Construct_void_ptr_bc344(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut RecursiveMutex;
        *p_1 = rt::zeroed!(RecursiveMutex);
        RecursiveMutex::ctor(p_1);
    }
}

impl DefaultConstructTrait<ResourceAvailableCurrencies> {
    #[inline]
    pub unsafe fn base_Construct_void_ptr_79958(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut ResourceAvailableCurrencies;
        ResourceAvailableCurrencies::ctor(p_1);
    }
}

impl DefaultConstructTrait<CalendarCache> {
    #[inline]
    pub unsafe fn base_Construct_void_ptr_75f58(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut CalendarCache;
        *p_1 = rt::zeroed!(CalendarCache);
        CalendarCache::ctor(p_1);
    }
}

impl DefaultConstructTrait<CollatorAvailableLocales> {
    #[inline]
    pub unsafe fn base_Construct_void_ptr_b0242(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut CollatorAvailableLocales;
        CollatorAvailableLocales::ctor(p_1);
    }
}

impl DefaultConstructTrait<DateFormatCache> {
    #[inline]
    pub unsafe fn base_Construct_void_ptr_8c559(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut DateFormatCache;
        *p_1 = rt::zeroed!(DateFormatCache);
        DateFormatCache::ctor(p_1);
    }
}

impl DefaultConstructTrait<DateTimePatternGeneratorCache> {
    #[inline]
    pub unsafe fn base_Construct_void_ptr_26e54(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut DateTimePatternGeneratorCache;
        *p_1 = rt::zeroed!(DateTimePatternGeneratorCache);
        DateTimePatternGeneratorCache::ctor(p_1);
    }
}

impl DefaultConstructTrait<PatternItems> {
    #[inline]
    pub unsafe fn base_Construct_void_ptr_427cd(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut PatternItems;
        PatternItems::ctor(p_1);
    }
}

impl DefaultConstructTrait<PluralRulesAvailableLocales> {
    #[inline]
    pub unsafe fn base_Construct_void_ptr_4c8fa(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut PluralRulesAvailableLocales;
        PluralRulesAvailableLocales::ctor(p_1);
    }
}

impl DefaultConstructTrait<SpecialTimeZoneMap> {
    #[inline]
    pub unsafe fn base_Construct_void_ptr_93afd(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut SpecialTimeZoneMap;
        SpecialTimeZoneMap::ctor(p_1);
    }
}

impl DefaultConstructTrait<UnitFactory> {
    #[inline]
    pub unsafe fn base_Construct_void_ptr_3380b(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut UnitFactory;
        UnitFactory::ctor(p_1);
    }
}

impl DefaultConstructTrait<ICStats> {
    #[inline]
    pub unsafe fn base_Construct_void_ptr_19e4c(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut ICStats;
        ICStats::ctor(p_1);
    }
}

impl DefaultConstructTrait<Intl_AvailableLocales<crate::src::objects::intl_objects::CheckCalendar>> {
    #[inline]
    pub unsafe fn base_Construct_void_ptr_5f7c5(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut Intl_AvailableLocales<crate::src::objects::intl_objects::CheckCalendar>;
        Intl_AvailableLocales::<crate::src::objects::intl_objects::CheckCalendar>::internal_ctor_0f5e3(p_1);
    }
}

impl DefaultConstructTrait<Intl_AvailableLocales<CheckCalendar>> {
    #[inline]
    pub unsafe fn base_Construct_void_ptr_a086a(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut Intl_AvailableLocales<CheckCalendar>;
        Intl_AvailableLocales::<CheckCalendar>::internal_ctor_e45a2(p_1);
    }
}

impl DefaultConstructTrait<Intl_AvailableLocales<CheckListPattern>> {
    #[inline]
    pub unsafe fn base_Construct_void_ptr_7f1a1(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut Intl_AvailableLocales<CheckListPattern>;
        Intl_AvailableLocales::<CheckListPattern>::internal_ctor_883c6(p_1);
    }
}

impl DefaultConstructTrait<Intl_AvailableLocales<CheckNumberElements>> {
    #[inline]
    pub unsafe fn base_Construct_void_ptr_f909f(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut Intl_AvailableLocales<CheckNumberElements>;
        Intl_AvailableLocales::<CheckNumberElements>::internal_ctor_aa24a(p_1);
    }
}

impl DefaultConstructTrait<Intl_AvailableLocales<Intl_SkipResourceCheck>> {
    #[inline]
    pub unsafe fn base_Construct_void_ptr_681e5(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut Intl_AvailableLocales<Intl_SkipResourceCheck>;
        Intl_AvailableLocales::<Intl_SkipResourceCheck>::internal_ctor_27709(p_1);
    }
}

impl LazyInstanceImpl_ae3c {
    #[inline]
    pub unsafe fn base_InitInstance_void_ptr_402ea(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<vector_HeapBase_ptr>::InitStorageUsingTrait_7eab(storage as *mut [i8; 24]);
    }

    #[inline]
    pub unsafe fn base_Init_const_916a2(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::base_InitInstance_void_ptr_402ea),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn base_Pointer_5457b(this: *mut Self) -> *mut vector_HeapBase_ptr {
        Self::base_Init_const_916a2(this);
        StaticallyAllocatedInstanceTrait::<vector_HeapBase_ptr>::MutableInstance::<24>(&raw mut (*this).storage_)
    }
}

impl LazyRecursiveMutex {
    #[inline]
    pub unsafe fn base_InitInstance_void_ptr_c32fe(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<RecursiveMutex>::InitStorageUsingTrait_55e4(storage as *mut [i8; 16]);
    }

    #[inline]
    pub unsafe fn base_Init_const_ea56d(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::base_InitInstance_void_ptr_c32fe),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn base_Pointer_b39cb(this: *mut Self) -> *mut RecursiveMutex {
        Self::base_Init_const_ea56d(this);
        StaticallyAllocatedInstanceTrait::<RecursiveMutex>::MutableInstance::<16>(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_7b35 {
    #[inline]
    pub unsafe fn base_InitInstance_void_ptr_29a46(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<ResourceAvailableCurrencies>::InitStorageUsingTrait_59b2(
            storage as *mut [i8; 24],
        );
    }

    #[inline]
    pub unsafe fn base_Init_const_51eff(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::base_InitInstance_void_ptr_29a46),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn base_Pointer_ada78(this: *mut Self) -> *mut ResourceAvailableCurrencies {
        Self::base_Init_const_51eff(this);
        StaticallyAllocatedInstanceTrait::<ResourceAvailableCurrencies>::MutableInstance::<24>(
            &raw mut (*this).storage_,
        )
    }
}

impl LazyInstanceImpl_CalendarCache_b747 {
    #[inline]
    pub unsafe fn base_InitInstance_void_ptr_02566(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<CalendarCache>::InitStorageUsingTrait_3b4a(storage as *mut [i8; 312]);
    }

    #[inline]
    pub unsafe fn base_Init_const_5a050(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::base_InitInstance_void_ptr_02566),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn base_Pointer_b1bf0(this: *mut Self) -> *mut CalendarCache {
        Self::base_Init_const_5a050(this);
        StaticallyAllocatedInstanceTrait::<CalendarCache>::MutableInstance::<312>(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_1469 {
    #[inline]
    pub unsafe fn base_InitInstance_void_ptr_762fb(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<CollatorAvailableLocales>::InitStorageUsingTrait_771c(
            storage as *mut [i8; 32],
        );
    }

    #[inline]
    pub unsafe fn base_Init_const_2c38d(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::base_InitInstance_void_ptr_762fb),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn base_Pointer_dd01c(this: *mut Self) -> *mut CollatorAvailableLocales {
        Self::base_Init_const_2c38d(this);
        StaticallyAllocatedInstanceTrait::<CollatorAvailableLocales>::MutableInstance::<32>(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_DateFormatCache_9311 {
    #[inline]
    pub unsafe fn base_InitInstance_void_ptr_ce3c7(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<DateFormatCache>::InitStorageUsingTrait_7e9c(storage as *mut [i8; 312]);
    }

    #[inline]
    pub unsafe fn base_Init_const_8f5cc(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::base_InitInstance_void_ptr_ce3c7),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn base_Pointer_9b4be(this: *mut Self) -> *mut DateFormatCache {
        Self::base_Init_const_8f5cc(this);
        StaticallyAllocatedInstanceTrait::<DateFormatCache>::MutableInstance::<312>(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_3948 {
    #[inline]
    pub unsafe fn base_InitInstance_void_ptr_aea55(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<DateTimePatternGeneratorCache>::InitStorageUsingTrait_8298(
            storage as *mut [i8; 312],
        );
    }

    #[inline]
    pub unsafe fn base_Init_const_278b6(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::base_InitInstance_void_ptr_aea55),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn base_Pointer_6e111(this: *mut Self) -> *mut DateTimePatternGeneratorCache {
        Self::base_Init_const_278b6(this);
        StaticallyAllocatedInstanceTrait::<DateTimePatternGeneratorCache>::MutableInstance::<312>(
            &raw mut (*this).storage_,
        )
    }
}

impl LazyInstanceImpl_Pattern_09c6 {
    #[inline]
    pub unsafe fn base_InitInstance_void_ptr_96334(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<Pattern>::InitStorageUsingTrait_H11Trait(storage as *mut [i8; 32]);
    }

    #[inline]
    pub unsafe fn base_Init_const_304bf(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::base_InitInstance_void_ptr_96334),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn base_Pointer_650c5(this: *mut Self) -> *mut Pattern {
        Self::base_Init_const_304bf(this);
        StaticallyAllocatedInstanceTrait::<Pattern>::MutableInstance::<32>(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_Pattern_931b {
    #[inline]
    pub unsafe fn base_InitInstance_void_ptr_00caf(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<Pattern>::InitStorageUsingTrait_H12Trait(storage as *mut [i8; 32]);
    }

    #[inline]
    pub unsafe fn base_Init_const_c0a65(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::base_InitInstance_void_ptr_00caf),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn base_Pointer_5cd47(this: *mut Self) -> *mut Pattern {
        Self::base_Init_const_c0a65(this);
        StaticallyAllocatedInstanceTrait::<Pattern>::MutableInstance::<32>(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_Pattern_6f6d {
    #[inline]
    pub unsafe fn base_InitInstance_void_ptr_77245(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<Pattern>::InitStorageUsingTrait_H23Trait(storage as *mut [i8; 32]);
    }

    #[inline]
    pub unsafe fn base_Init_const_c0acd(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::base_InitInstance_void_ptr_77245),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn base_Pointer_c7e86(this: *mut Self) -> *mut Pattern {
        Self::base_Init_const_c0acd(this);
        StaticallyAllocatedInstanceTrait::<Pattern>::MutableInstance::<32>(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_Pattern_37b9 {
    #[inline]
    pub unsafe fn base_InitInstance_void_ptr_52b93(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<Pattern>::InitStorageUsingTrait_H24Trait(storage as *mut [i8; 32]);
    }

    #[inline]
    pub unsafe fn base_Init_const_01106(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::base_InitInstance_void_ptr_52b93),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn base_Pointer_f460d(this: *mut Self) -> *mut Pattern {
        Self::base_Init_const_01106(this);
        StaticallyAllocatedInstanceTrait::<Pattern>::MutableInstance::<32>(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_Pattern_64a7 {
    #[inline]
    pub unsafe fn base_InitInstance_void_ptr_71264(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<Pattern>::InitStorageUsingTrait_HDefaultTrait(storage as *mut [i8; 32]);
    }

    #[inline]
    pub unsafe fn base_Init_const_be97d(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::base_InitInstance_void_ptr_71264),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn base_Pointer_d85ad(this: *mut Self) -> *mut Pattern {
        Self::base_Init_const_be97d(this);
        StaticallyAllocatedInstanceTrait::<Pattern>::MutableInstance::<32>(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_PatternItems_025c {
    #[inline]
    pub unsafe fn base_InitInstance_void_ptr_d8351(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<PatternItems>::InitStorageUsingTrait_bdd9(storage as *mut [i8; 32]);
    }

    #[inline]
    pub unsafe fn base_Init_const_f175a(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::base_InitInstance_void_ptr_d8351),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn base_Pointer_abaa8(this: *mut Self) -> *mut PatternItems {
        Self::base_Init_const_f175a(this);
        StaticallyAllocatedInstanceTrait::<PatternItems>::MutableInstance::<32>(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_8e6d {
    #[inline]
    pub unsafe fn base_InitInstance_void_ptr_b77ee(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<PluralRulesAvailableLocales>::InitStorageUsingTrait_06b4(
            storage as *mut [i8; 24],
        );
    }

    #[inline]
    pub unsafe fn base_Init_const_7745b(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::base_InitInstance_void_ptr_b77ee),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn base_Pointer_2d794(this: *mut Self) -> *mut PluralRulesAvailableLocales {
        Self::base_Init_const_7745b(this);
        StaticallyAllocatedInstanceTrait::<PluralRulesAvailableLocales>::MutableInstance::<24>(
            &raw mut (*this).storage_,
        )
    }
}

impl LazyInstanceImpl_2e52 {
    #[inline]
    pub unsafe fn base_InitInstance_void_ptr_9c770(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<SpecialTimeZoneMap>::InitStorageUsingTrait_bb6a(storage as *mut [i8; 24]);
    }

    #[inline]
    pub unsafe fn base_Init_const_e648f(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::base_InitInstance_void_ptr_9c770),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn base_Pointer_63e87(this: *mut Self) -> *mut SpecialTimeZoneMap {
        Self::base_Init_const_e648f(this);
        StaticallyAllocatedInstanceTrait::<SpecialTimeZoneMap>::MutableInstance::<24>(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_UnitFactory_8ed1 {
    #[inline]
    pub unsafe fn base_InitInstance_void_ptr_7bb27(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<UnitFactory>::InitStorageUsingTrait_7379(storage as *mut [i8; 32]);
    }

    #[inline]
    pub unsafe fn base_Init_const_bb425(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::base_InitInstance_void_ptr_7bb27),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn base_Pointer_61faa(this: *mut Self) -> *mut UnitFactory {
        Self::base_Init_const_bb425(this);
        StaticallyAllocatedInstanceTrait::<UnitFactory>::MutableInstance::<32>(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_ICStats_713d {
    #[inline]
    pub unsafe fn base_InitInstance_void_ptr_055ab(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<ICStats>::InitStorageUsingTrait_DefaultConstructTrait_ICStats(
            storage as *mut [i8; 128],
        );
    }

    #[inline]
    pub unsafe fn base_Init_const_1dec9(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::base_InitInstance_void_ptr_055ab),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn base_Pointer_bd6f4(this: *mut Self) -> *mut ICStats {
        Self::base_Init_const_1dec9(this);
        StaticallyAllocatedInstanceTrait::<ICStats>::MutableInstance::<128>(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_5e58 {
    #[inline]
    pub unsafe fn base_InitInstance_void_ptr_2e1fe(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<Intl_AvailableLocales<CheckCalendar>>::InitStorageUsingTrait_9890(
            storage as *mut [i8; 24],
        );
    }

    #[inline]
    pub unsafe fn base_Init_const_8de9e(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::base_InitInstance_void_ptr_2e1fe),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn base_Pointer_7d5c5(this: *mut Self) -> *mut Intl_AvailableLocales<CheckCalendar> {
        Self::base_Init_const_8de9e(this);
        StaticallyAllocatedInstanceTrait::<Intl_AvailableLocales<CheckCalendar>>::MutableInstance::<24>(
            &raw mut (*this).storage_,
        )
    }
}

impl LazyInstanceImpl_cbaa {
    #[inline]
    pub unsafe fn base_InitInstance_void_ptr_7b26b(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<Intl_AvailableLocales<crate::src::objects::intl_objects::CheckCalendar>>::InitStorageUsingTrait_c20b(storage as *mut [i8; 24]);
    }

    #[inline]
    pub unsafe fn base_Init_const_edc3f(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::base_InitInstance_void_ptr_7b26b),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn base_Pointer_a9d0e(
        this: *mut Self,
    ) -> *mut Intl_AvailableLocales<crate::src::objects::intl_objects::CheckCalendar> {
        Self::base_Init_const_edc3f(this);
        StaticallyAllocatedInstanceTrait::<Intl_AvailableLocales<crate::src::objects::intl_objects::CheckCalendar>>::MutableInstance::<24>(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_82f4 {
    #[inline]
    pub unsafe fn base_InitInstance_void_ptr_42076(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<Intl_AvailableLocales<CheckListPattern>>::InitStorageUsingTrait_e234(
            storage as *mut [i8; 24],
        );
    }

    #[inline]
    pub unsafe fn base_Init_const_e3175(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::base_InitInstance_void_ptr_42076),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn base_Pointer_24896(this: *mut Self) -> *mut Intl_AvailableLocales<CheckListPattern> {
        Self::base_Init_const_e3175(this);
        StaticallyAllocatedInstanceTrait::<Intl_AvailableLocales<CheckListPattern>>::MutableInstance::<24>(
            &raw mut (*this).storage_,
        )
    }
}

impl LazyInstanceImpl_0828 {
    #[inline]
    pub unsafe fn base_InitInstance_void_ptr_614bb(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<Intl_AvailableLocales<CheckNumberElements>>::InitStorageUsingTrait_f765(
            storage as *mut [i8; 24],
        );
    }

    #[inline]
    pub unsafe fn base_Init_const_d6d3e(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::base_InitInstance_void_ptr_614bb),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn base_Pointer_3f585(this: *mut Self) -> *mut Intl_AvailableLocales<CheckNumberElements> {
        Self::base_Init_const_d6d3e(this);
        StaticallyAllocatedInstanceTrait::<Intl_AvailableLocales<CheckNumberElements>>::MutableInstance::<24>(
            &raw mut (*this).storage_,
        )
    }
}

impl LazyInstanceImpl_AvailableLocales_56a3 {
    #[inline]
    pub unsafe fn base_InitInstance_void_ptr_36df7(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<Intl_AvailableLocales<Intl_SkipResourceCheck>>::InitStorageUsingTrait_4400(
            storage as *mut [i8; 24],
        );
    }

    #[inline]
    pub unsafe fn base_Init_const_742e6(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::base_InitInstance_void_ptr_36df7),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn base_Pointer_06875(this: *mut Self) -> *mut Intl_AvailableLocales<Intl_SkipResourceCheck> {
        Self::base_Init_const_742e6(this);
        StaticallyAllocatedInstanceTrait::<Intl_AvailableLocales<Intl_SkipResourceCheck>>::MutableInstance::<24>(
            &raw mut (*this).storage_,
        )
    }
}

impl LeakyObject<__RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener, 8> {
    #[inline]
    pub unsafe fn base_ctor_233_68d5a(this: *mut Self) {
        rt::new_at(
            &raw mut (*this).storage_ as *mut __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener,
            __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener::new(),
        );
    }
}

impl LeakyObject<TypeCache, 696> {
    #[inline]
    pub unsafe fn base_ctor_233_d9d56(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut TypeCache;
        TypeCache::ctor(p_1);
    }

    #[inline]
    pub unsafe fn base_get_2f7ae(this: *mut Self) -> *const TypeCache { &raw mut (*this).storage_ as *const TypeCache }
}

impl LeakyObject<CagedHeap, 40> {
    #[inline]
    pub unsafe fn ctor_PageAllocator_ref_usize_ref(this: *mut Self, args: *mut PageAllocator, args_2: usize) {
        let p_1 = &raw mut (*this).storage_ as *mut CagedHeap;
        CagedHeap::ctor(p_1, args, args_2);
    }
}

impl LeakyObject<YoungGenerationEnabler, 16> {
    #[inline]
    pub unsafe fn base_ctor_233_ccc0c(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut YoungGenerationEnabler;
        *p_1 = rt::zeroed!(YoungGenerationEnabler);
        YoungGenerationEnabler::ctor(p_1);
    }
}

impl LeakyObject<InstructionTable, 6144> {
    #[inline]
    pub unsafe fn base_ctor_233_1b9ab(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut InstructionTable;
        InstructionTable::ctor(p_1);
    }
}

impl LeakyObject<WasmCompileControlsMap, 24> {
    #[inline]
    pub unsafe fn base_ctor_233_05fa0(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut WasmCompileControlsMap;
        WasmCompileControlsMap::ctor(p_1);
    }
}

impl LeakyObject<set_string_view, 24> {
    #[inline]
    pub unsafe fn ctor_initializer_list_string_view(this: *mut Self, args: initializer_list_string_view) {
        let p_1 = &raw mut (*this).storage_ as *mut set_string_view;
        set_string_view::ctor_initializer_list_string_view(p_1, args, rt::zeroed!(less_string_view));
    }
}

impl LeakyObject<TracingController, 8> {
    #[inline]
    pub unsafe fn base_ctor_233_9b7d5(this: *mut Self) {
        rt::new_at(&raw mut (*this).storage_ as *mut TracingController, TracingController::new());
    }
}

impl LeakyObject<crate::src::base::page_allocator::PageAllocator, 24> {
    #[inline]
    pub unsafe fn base_ctor_233_39f90(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut crate::src::base::page_allocator::PageAllocator;
        crate::src::base::page_allocator::PageAllocator::ctor(p_1);
    }
}

impl LeakyObject<RecursiveMutex, 16> {
    #[inline]
    pub unsafe fn base_ctor_233_b60cc(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut RecursiveMutex;
        *p_1 = rt::zeroed!(RecursiveMutex);
        RecursiveMutex::ctor(p_1);
    }
}

impl LeakyObject<VirtualAddressSpace, 48> {
    #[inline]
    pub unsafe fn base_ctor_233_da077(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut VirtualAddressSpace;
        VirtualAddressSpace::ctor(p_1);
    }
}

impl LeakyObject<ArchDefaultRegisterConfiguration, 480> {
    #[inline]
    pub unsafe fn base_ctor_233_74a46(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut ArchDefaultRegisterConfiguration;
        ArchDefaultRegisterConfiguration::ctor(p_1);
    }
}

impl LeakyObject<CpuProfilersManager, 48> {
    #[inline]
    pub unsafe fn base_ctor_233_3f226(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut CpuProfilersManager;
        *p_1 = rt::zeroed!(CpuProfilersManager);
        CpuProfilersManager::ctor(p_1);
    }
}

impl LeakyObject<GlobalBackingStoreRegistryImpl, 48> {
    #[inline]
    pub unsafe fn base_ctor_233_4ba4b(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut GlobalBackingStoreRegistryImpl;
        *p_1 = rt::zeroed!(GlobalBackingStoreRegistryImpl);
        GlobalBackingStoreRegistryImpl::ctor(p_1);
    }
}

impl LeakyObject<PageAllocatorInitializer, 8> {
    #[inline]
    pub unsafe fn base_ctor_233_d5ee4(this: *mut Self) {
        rt::new_at(&raw mut (*this).storage_ as *mut PageAllocatorInitializer, PageAllocatorInitializer::new());
    }
}

impl LeakyObject<BasicBlockProfiler, 32> {
    #[inline]
    pub unsafe fn base_ctor_233_a9f09(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut BasicBlockProfiler;
        *p_1 = rt::zeroed!(BasicBlockProfiler);
        BasicBlockProfiler::ctor(p_1);
    }
}

impl LeakyObject<BuiltinsCallGraph, 48> {
    #[inline]
    pub unsafe fn base_ctor_233_59a36(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut BuiltinsCallGraph;
        BuiltinsCallGraph::ctor(p_1);
    }
}

impl LeakyObject<CodeEntry, 80> {
    #[inline]
    pub unsafe fn ctor_CodeTag_b1ff(
        this: *mut Self,
        args: LogEventListener_CodeTag,
        args_2: *const i8,
        args_3: *const i8,
        args_4: LineAndColumn,
        args_5: *mut *mut rt::c_void,
        args_6: *mut bool,
        args_7: *mut CodeEntry_CodeType,
    ) {
        rt::new_at(
            &raw mut (*this).storage_ as *mut CodeEntry,
            CodeEntry::new(
                args,
                args_2,
                args_3,
                args_4,
                unique_ptr_SourcePositionTable::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                *args_6,
                *args_7,
            ),
        );
    }
}

impl LeakyObject<CodeRangeAddressHint, 48> {
    #[inline]
    pub unsafe fn base_ctor_233_0cf91(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut CodeRangeAddressHint;
        *p_1 = rt::zeroed!(CodeRangeAddressHint);
        CodeRangeAddressHint::ctor(p_1);
    }
}

impl LeakyObject<FutexWaitList, 520> {
    #[inline]
    pub unsafe fn base_ctor_233_6658a(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut FutexWaitList;
        *p_1 = rt::zeroed!(FutexWaitList);
        FutexWaitList::ctor(p_1);
    }
}

impl LeakyObject<Sandbox, 104> {
    #[inline]
    pub unsafe fn base_ctor_233_6b80d(this: *mut Self) {
        rt::new_at(&raw mut (*this).storage_ as *mut Sandbox, Sandbox::new());
    }
}

impl LeakyObject<CommonOperatorGlobalCache, 6184> {
    #[inline]
    pub unsafe fn base_ctor_233_21e75(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut CommonOperatorGlobalCache;
        *p_1 = rt::zeroed!(CommonOperatorGlobalCache);
        CommonOperatorGlobalCache::ctor(p_1);
    }
}

impl LeakyObject<JSOperatorGlobalCache, 1656> {
    #[inline]
    pub unsafe fn base_ctor_233_814c9(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut JSOperatorGlobalCache;
        *p_1 = rt::zeroed!(JSOperatorGlobalCache);
        JSOperatorGlobalCache::ctor(p_1);
    }
}

impl LeakyObject<MachineOperatorGlobalCache, 43728> {
    #[inline]
    pub unsafe fn base_ctor_233_1e0f7(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut MachineOperatorGlobalCache;
        *p_1 = rt::zeroed!(MachineOperatorGlobalCache);
        MachineOperatorGlobalCache::ctor(p_1);
    }
}

impl LeakyObject<SimplifiedOperatorGlobalCache, 21160> {
    #[inline]
    pub unsafe fn base_ctor_233_a44b2(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut SimplifiedOperatorGlobalCache;
        *p_1 = rt::zeroed!(SimplifiedOperatorGlobalCache);
        SimplifiedOperatorGlobalCache::ctor(p_1);
    }
}

impl LeakyObject<BytecodePeepholeSequences, 144> {
    #[inline]
    pub unsafe fn base_ctor_233_83308(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut BytecodePeepholeSequences;
        BytecodePeepholeSequences::ctor(p_1);
    }
}

impl LeakyObject<WasmCodePointerTable, 80> {
    #[inline]
    pub unsafe fn base_ctor_233_97e87(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut WasmCodePointerTable;
        *p_1 = rt::zeroed!(WasmCodePointerTable);
        WasmCodePointerTable::ctor(p_1);
    }
}

impl LeakyObject<WasmTracesForTesting, 56> {
    #[inline]
    pub unsafe fn base_ctor_233_d0465(this: *mut Self) {
        rt::new_at(&raw mut (*this).storage_ as *mut WasmTracesForTesting, WasmTracesForTesting::new());
    }
}

impl LeakyObject<SamplerManager, 48> {
    #[inline]
    pub unsafe fn base_ctor_233_aba82(this: *mut Self) {
        rt::new_at(&raw mut (*this).storage_ as *mut SamplerManager, SamplerManager::new());
    }
}
