// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/lazy-instance.h

use crate::include::v8_platform::{PageAllocator, TracingController};
use crate::lib::__atomic::atomic::atomic_u8;
use crate::lib::initializer_list::initializer_list_string_view;
use crate::src::base::lazy_instance::ThreadSafeInitOnceTrait;
use crate::src::base::platform::mutex::RecursiveMutex;
use crate::src::base::virtual_address_space::VirtualAddressSpace;
use crate::src::codegen::register_configuration::ArchDefaultRegisterConfiguration;
use crate::src::compiler::common_operator::CommonOperatorGlobalCache;
use crate::src::compiler::js_operator::JSOperatorGlobalCache;
use crate::src::compiler::machine_operator::MachineOperatorGlobalCache;
use crate::src::compiler::simplified_operator::SimplifiedOperatorGlobalCache;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::copies::lib::__functional::operations::less_string_view;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_SourcePositionTable;
use crate::src::copies::lib::__vector::vector::vector_HeapBase_ptr;
use crate::src::copies::lib::map::WasmCompileControlsMap;
use crate::src::copies::lib::set::set_string_view;
use crate::src::copies::lib::unordered_map::{unordered_map_InstanceType_fa78, unordered_map_string_InstanceType};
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
use crate::src::objects::intl_objects::{
    Intl_AvailableLocales, Intl_AvailableLocales_CheckListPattern, Intl_AvailableLocales_CheckNumberElements,
    ResourceAvailableCurrencies, internal_Intl_AvailableLocales_CheckCalendar_49476,
    internal_Intl_AvailableLocales_CheckCalendar_ac9fb,
};
use crate::src::objects::js_collator::CollatorAvailableLocales;
use crate::src::objects::js_date_time_format::{
    CalendarCache, DateFormatCache, DateTimePatternGeneratorCache, H11Trait, H12Trait, H23Trait, H24Trait,
    HDefaultTrait, Pattern, PatternItems, SpecialTimeZoneMap,
};
use crate::src::objects::js_number_format::UnitFactory;
use crate::src::objects::js_plural_rules::PluralRulesAvailableLocales;
use crate::src::profiler::cpu_profiler::CpuProfilersManager;
use crate::src::profiler::profile_generator::{CodeEntry, CodeEntry_CodeType, LineAndColumn};
use crate::src::regexp::regexp_bytecode_peephole::BytecodePeepholeSequences;
use crate::src::runtime::runtime_test::__RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener;
use crate::src::sandbox::sandbox::Sandbox;
use crate::src::utils::allocation::PageAllocatorInitializer;
use crate::src::wasm::wasm_code_pointer_table::WasmCodePointerTable;
use crate::src::wasm::wasm_tracing::WasmTracesForTesting;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticallyAllocatedInstanceTrait_vector_HeapBase_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticallyAllocatedInstanceTrait_RecursiveMutex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticallyAllocatedInstanceTrait_ResourceAvailableCurrencies {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticallyAllocatedInstanceTrait_CalendarCache {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticallyAllocatedInstanceTrait_CollatorAvailableLocales {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticallyAllocatedInstanceTrait_DateFormatCache {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticallyAllocatedInstanceTrait_DateTimePatternGeneratorCache {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticallyAllocatedInstanceTrait_Pattern {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticallyAllocatedInstanceTrait_PatternItems {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticallyAllocatedInstanceTrait_PluralRulesAvailableLocales {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticallyAllocatedInstanceTrait_SpecialTimeZoneMap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticallyAllocatedInstanceTrait_UnitFactory {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticallyAllocatedInstanceTrait_ICStats {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_StaticallyAllocatedInstanceTrait_AvailableLocales_CheckCalendar_cf2e8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_StaticallyAllocatedInstanceTrait_AvailableLocales_CheckCalendar_81d81 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticallyAllocatedInstanceTrait_60c1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticallyAllocatedInstanceTrait_ac7a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticallyAllocatedInstanceTrait_AvailableLocales {
    pub _empty: u8,
}

impl StaticallyAllocatedInstanceTrait_vector_HeapBase_ptr {
    #[inline]
    pub unsafe fn MutableInstance(storage: *mut [i8; 24]) -> *mut vector_HeapBase_ptr {
        storage as *mut vector_HeapBase_ptr
    }
}

impl StaticallyAllocatedInstanceTrait_RecursiveMutex {
    #[inline]
    pub unsafe fn MutableInstance(storage: *mut [i8; 16]) -> *mut RecursiveMutex { storage as *mut RecursiveMutex }
}

impl StaticallyAllocatedInstanceTrait_ResourceAvailableCurrencies {
    #[inline]
    pub unsafe fn MutableInstance(storage: *mut [i8; 24]) -> *mut ResourceAvailableCurrencies {
        storage as *mut ResourceAvailableCurrencies
    }
}

impl StaticallyAllocatedInstanceTrait_CalendarCache {
    #[inline]
    pub unsafe fn MutableInstance(storage: *mut [i8; 312]) -> *mut CalendarCache { storage as *mut CalendarCache }
}

impl StaticallyAllocatedInstanceTrait_CollatorAvailableLocales {
    #[inline]
    pub unsafe fn MutableInstance(storage: *mut [i8; 32]) -> *mut CollatorAvailableLocales {
        storage as *mut CollatorAvailableLocales
    }
}

impl StaticallyAllocatedInstanceTrait_DateFormatCache {
    #[inline]
    pub unsafe fn MutableInstance(storage: *mut [i8; 312]) -> *mut DateFormatCache { storage as *mut DateFormatCache }
}

impl StaticallyAllocatedInstanceTrait_DateTimePatternGeneratorCache {
    #[inline]
    pub unsafe fn MutableInstance(storage: *mut [i8; 312]) -> *mut DateTimePatternGeneratorCache {
        storage as *mut DateTimePatternGeneratorCache
    }
}

impl StaticallyAllocatedInstanceTrait_Pattern {
    #[inline]
    pub unsafe fn MutableInstance(storage: *mut [i8; 32]) -> *mut Pattern { storage as *mut Pattern }
}

impl StaticallyAllocatedInstanceTrait_PatternItems {
    #[inline]
    pub unsafe fn MutableInstance(storage: *mut [i8; 32]) -> *mut PatternItems { storage as *mut PatternItems }
}

impl StaticallyAllocatedInstanceTrait_PluralRulesAvailableLocales {
    #[inline]
    pub unsafe fn MutableInstance(storage: *mut [i8; 24]) -> *mut PluralRulesAvailableLocales {
        storage as *mut PluralRulesAvailableLocales
    }
}

impl StaticallyAllocatedInstanceTrait_SpecialTimeZoneMap {
    #[inline]
    pub unsafe fn MutableInstance(storage: *mut [i8; 24]) -> *mut SpecialTimeZoneMap {
        storage as *mut SpecialTimeZoneMap
    }
}

impl StaticallyAllocatedInstanceTrait_UnitFactory {
    #[inline]
    pub unsafe fn MutableInstance(storage: *mut [i8; 32]) -> *mut UnitFactory { storage as *mut UnitFactory }
}

impl StaticallyAllocatedInstanceTrait_ICStats {
    #[inline]
    pub unsafe fn MutableInstance(storage: *mut [i8; 128]) -> *mut ICStats { storage as *mut ICStats }
}

impl base_StaticallyAllocatedInstanceTrait_AvailableLocales_CheckCalendar_cf2e8 {
    #[inline]
    pub unsafe fn MutableInstance(storage: *mut [i8; 24]) -> *mut internal_Intl_AvailableLocales_CheckCalendar_ac9fb {
        storage as *mut internal_Intl_AvailableLocales_CheckCalendar_ac9fb
    }
}

impl base_StaticallyAllocatedInstanceTrait_AvailableLocales_CheckCalendar_81d81 {
    #[inline]
    pub unsafe fn MutableInstance(storage: *mut [i8; 24]) -> *mut internal_Intl_AvailableLocales_CheckCalendar_49476 {
        storage as *mut internal_Intl_AvailableLocales_CheckCalendar_49476
    }
}

impl StaticallyAllocatedInstanceTrait_60c1 {
    #[inline]
    pub unsafe fn MutableInstance(storage: *mut [i8; 24]) -> *mut Intl_AvailableLocales_CheckListPattern {
        storage as *mut Intl_AvailableLocales_CheckListPattern
    }
}

impl StaticallyAllocatedInstanceTrait_ac7a {
    #[inline]
    pub unsafe fn MutableInstance(storage: *mut [i8; 24]) -> *mut Intl_AvailableLocales_CheckNumberElements {
        storage as *mut Intl_AvailableLocales_CheckNumberElements
    }
}

impl StaticallyAllocatedInstanceTrait_AvailableLocales {
    #[inline]
    pub unsafe fn MutableInstance(storage: *mut [i8; 24]) -> *mut Intl_AvailableLocales {
        storage as *mut Intl_AvailableLocales
    }
}

impl StaticallyAllocatedInstanceTrait_vector_HeapBase_ptr {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_7eab(storage: *mut [i8; 24]) {
        DefaultConstructTrait_vector_HeapBase_ptr::Construct(storage as *mut rt::c_void);
    }
}

impl StaticallyAllocatedInstanceTrait_RecursiveMutex {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_55e4(storage: *mut [i8; 16]) {
        DefaultConstructTrait_RecursiveMutex::Construct(storage as *mut rt::c_void);
    }
}

impl StaticallyAllocatedInstanceTrait_ResourceAvailableCurrencies {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_59b2(storage: *mut [i8; 24]) {
        DefaultConstructTrait_ResourceAvailableCurrencies::Construct(storage as *mut rt::c_void);
    }
}

impl StaticallyAllocatedInstanceTrait_CalendarCache {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_3b4a(storage: *mut [i8; 312]) {
        DefaultConstructTrait_CalendarCache::Construct(storage as *mut rt::c_void);
    }
}

impl StaticallyAllocatedInstanceTrait_CollatorAvailableLocales {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_771c(storage: *mut [i8; 32]) {
        DefaultConstructTrait_CollatorAvailableLocales::Construct(storage as *mut rt::c_void);
    }
}

impl StaticallyAllocatedInstanceTrait_DateFormatCache {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_7e9c(storage: *mut [i8; 312]) {
        DefaultConstructTrait_DateFormatCache::Construct(storage as *mut rt::c_void);
    }
}

impl StaticallyAllocatedInstanceTrait_DateTimePatternGeneratorCache {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_8298(storage: *mut [i8; 312]) {
        DefaultConstructTrait_DateTimePatternGeneratorCache::Construct(storage as *mut rt::c_void);
    }
}

impl StaticallyAllocatedInstanceTrait_Pattern {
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

impl StaticallyAllocatedInstanceTrait_PatternItems {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_bdd9(storage: *mut [i8; 32]) {
        DefaultConstructTrait_PatternItems::Construct(storage as *mut rt::c_void);
    }
}

impl StaticallyAllocatedInstanceTrait_PluralRulesAvailableLocales {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_06b4(storage: *mut [i8; 24]) {
        DefaultConstructTrait_PluralRulesAvailableLocales::Construct(storage as *mut rt::c_void);
    }
}

impl StaticallyAllocatedInstanceTrait_SpecialTimeZoneMap {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_bb6a(storage: *mut [i8; 24]) {
        DefaultConstructTrait_SpecialTimeZoneMap::Construct(storage as *mut rt::c_void);
    }
}

impl StaticallyAllocatedInstanceTrait_UnitFactory {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_7379(storage: *mut [i8; 32]) {
        DefaultConstructTrait_UnitFactory::Construct(storage as *mut rt::c_void);
    }
}

impl StaticallyAllocatedInstanceTrait_ICStats {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_DefaultConstructTrait_ICStats(storage: *mut [i8; 128]) {
        DefaultConstructTrait_ICStats::Construct(storage as *mut rt::c_void);
    }
}

impl base_StaticallyAllocatedInstanceTrait_AvailableLocales_CheckCalendar_81d81 {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_9890(storage: *mut [i8; 24]) {
        base_DefaultConstructTrait_AvailableLocales_CheckCalendar_12d87::Construct(storage as *mut rt::c_void);
    }
}

impl base_StaticallyAllocatedInstanceTrait_AvailableLocales_CheckCalendar_cf2e8 {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_c20b(storage: *mut [i8; 24]) {
        base_DefaultConstructTrait_AvailableLocales_CheckCalendar_b58cb::Construct(storage as *mut rt::c_void);
    }
}

impl StaticallyAllocatedInstanceTrait_60c1 {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_e234(storage: *mut [i8; 24]) {
        DefaultConstructTrait_5268::Construct(storage as *mut rt::c_void);
    }
}

impl StaticallyAllocatedInstanceTrait_ac7a {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_f765(storage: *mut [i8; 24]) {
        DefaultConstructTrait_1a26::Construct(storage as *mut rt::c_void);
    }
}

impl StaticallyAllocatedInstanceTrait_AvailableLocales {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_4400(storage: *mut [i8; 24]) {
        DefaultConstructTrait_AvailableLocales::Construct(storage as *mut rt::c_void);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultConstructTrait_vector_HeapBase_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultConstructTrait_RecursiveMutex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultConstructTrait_ResourceAvailableCurrencies {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultConstructTrait_CalendarCache {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultConstructTrait_CollatorAvailableLocales {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultConstructTrait_DateFormatCache {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultConstructTrait_DateTimePatternGeneratorCache {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultConstructTrait_PatternItems {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultConstructTrait_PluralRulesAvailableLocales {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultConstructTrait_SpecialTimeZoneMap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultConstructTrait_UnitFactory {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultConstructTrait_ICStats {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_DefaultConstructTrait_AvailableLocales_CheckCalendar_12d87 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_DefaultConstructTrait_AvailableLocales_CheckCalendar_b58cb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultConstructTrait_5268 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultConstructTrait_1a26 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultConstructTrait_AvailableLocales {
    pub _empty: u8,
}

impl DefaultConstructTrait_vector_HeapBase_ptr {
    // Constructs the provided object which was already allocated.
    #[inline]
    pub unsafe fn Construct(allocated_ptr: *mut rt::c_void) {
        rt::new_at(allocated_ptr as *mut vector_HeapBase_ptr, vector_HeapBase_ptr::new());
    }
}

impl DefaultConstructTrait_RecursiveMutex {
    #[inline]
    pub unsafe fn Construct(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut RecursiveMutex;
        *p_1 = rt::zeroed!(RecursiveMutex);
        RecursiveMutex::ctor(p_1);
        p_1;
    }
}

impl DefaultConstructTrait_ResourceAvailableCurrencies {
    #[inline]
    pub unsafe fn Construct(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut ResourceAvailableCurrencies;
        ResourceAvailableCurrencies::ctor(p_1);
        p_1;
    }
}

impl DefaultConstructTrait_CalendarCache {
    #[inline]
    pub unsafe fn Construct(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut CalendarCache;
        *p_1 = rt::zeroed!(CalendarCache);
        CalendarCache::ctor(p_1);
        p_1;
    }
}

impl DefaultConstructTrait_CollatorAvailableLocales {
    #[inline]
    pub unsafe fn Construct(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut CollatorAvailableLocales;
        CollatorAvailableLocales::ctor(p_1);
        p_1;
    }
}

impl DefaultConstructTrait_DateFormatCache {
    #[inline]
    pub unsafe fn Construct(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut DateFormatCache;
        *p_1 = rt::zeroed!(DateFormatCache);
        DateFormatCache::ctor(p_1);
        p_1;
    }
}

impl DefaultConstructTrait_DateTimePatternGeneratorCache {
    #[inline]
    pub unsafe fn Construct(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut DateTimePatternGeneratorCache;
        *p_1 = rt::zeroed!(DateTimePatternGeneratorCache);
        DateTimePatternGeneratorCache::ctor(p_1);
        p_1;
    }
}

impl DefaultConstructTrait_PatternItems {
    #[inline]
    pub unsafe fn Construct(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut PatternItems;
        PatternItems::ctor(p_1);
        p_1;
    }
}

impl DefaultConstructTrait_PluralRulesAvailableLocales {
    #[inline]
    pub unsafe fn Construct(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut PluralRulesAvailableLocales;
        PluralRulesAvailableLocales::ctor(p_1);
        p_1;
    }
}

impl DefaultConstructTrait_SpecialTimeZoneMap {
    #[inline]
    pub unsafe fn Construct(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut SpecialTimeZoneMap;
        SpecialTimeZoneMap::ctor(p_1);
        p_1;
    }
}

impl DefaultConstructTrait_UnitFactory {
    #[inline]
    pub unsafe fn Construct(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut UnitFactory;
        UnitFactory::ctor(p_1);
        p_1;
    }
}

impl DefaultConstructTrait_ICStats {
    #[inline]
    pub unsafe fn Construct(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut ICStats;
        ICStats::ctor(p_1);
        p_1;
    }
}

impl base_DefaultConstructTrait_AvailableLocales_CheckCalendar_b58cb {
    #[inline]
    pub unsafe fn Construct(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut internal_Intl_AvailableLocales_CheckCalendar_ac9fb;
        internal_Intl_AvailableLocales_CheckCalendar_ac9fb::ctor(p_1);
        p_1;
    }
}

impl base_DefaultConstructTrait_AvailableLocales_CheckCalendar_12d87 {
    #[inline]
    pub unsafe fn Construct(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut internal_Intl_AvailableLocales_CheckCalendar_49476;
        internal_Intl_AvailableLocales_CheckCalendar_49476::ctor(p_1);
        p_1;
    }
}

impl DefaultConstructTrait_5268 {
    #[inline]
    pub unsafe fn Construct(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut Intl_AvailableLocales_CheckListPattern;
        Intl_AvailableLocales_CheckListPattern::ctor(p_1);
        p_1;
    }
}

impl DefaultConstructTrait_1a26 {
    #[inline]
    pub unsafe fn Construct(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut Intl_AvailableLocales_CheckNumberElements;
        Intl_AvailableLocales_CheckNumberElements::ctor(p_1);
        p_1;
    }
}

impl DefaultConstructTrait_AvailableLocales {
    #[inline]
    pub unsafe fn Construct(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut Intl_AvailableLocales;
        Intl_AvailableLocales::ctor(p_1);
        p_1;
    }
}

// TODO(pliard): Handle instances destruction (using global destructors).
#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LazyInstanceImpl_ae3c {
    pub once_: atomic_u8,
    pub pad_1: [u8; 7],
    pub storage_: [i8; 24],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LazyRecursiveMutex {
    pub once_: atomic_u8,
    pub pad_1: [u8; 7],
    pub storage_: [i8; 16],
}

impl LazyRecursiveMutex {
    #[inline]
    pub unsafe fn new() -> Self { Self { once_: atomic_u8::new(), pad_1: [0; 7], storage_: [0; 16] } }
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LazyInstanceImpl_7b35 {
    pub once_: atomic_u8,
    pub pad_1: [u8; 7],
    pub storage_: [i8; 24],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LazyInstanceImpl_CalendarCache_b747 {
    pub once_: atomic_u8,
    pub pad_1: [u8; 7],
    pub storage_: [i8; 312],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LazyInstanceImpl_1469 {
    pub once_: atomic_u8,
    pub pad_1: [u8; 7],
    pub storage_: [i8; 32],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LazyInstanceImpl_DateFormatCache_9311 {
    pub once_: atomic_u8,
    pub pad_1: [u8; 7],
    pub storage_: [i8; 312],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LazyInstanceImpl_3948 {
    pub once_: atomic_u8,
    pub pad_1: [u8; 7],
    pub storage_: [i8; 312],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LazyInstanceImpl_Pattern_09c6 {
    pub once_: atomic_u8,
    pub pad_1: [u8; 7],
    pub storage_: [i8; 32],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LazyInstanceImpl_Pattern_931b {
    pub once_: atomic_u8,
    pub pad_1: [u8; 7],
    pub storage_: [i8; 32],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LazyInstanceImpl_Pattern_6f6d {
    pub once_: atomic_u8,
    pub pad_1: [u8; 7],
    pub storage_: [i8; 32],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LazyInstanceImpl_Pattern_37b9 {
    pub once_: atomic_u8,
    pub pad_1: [u8; 7],
    pub storage_: [i8; 32],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LazyInstanceImpl_Pattern_64a7 {
    pub once_: atomic_u8,
    pub pad_1: [u8; 7],
    pub storage_: [i8; 32],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LazyInstanceImpl_PatternItems_025c {
    pub once_: atomic_u8,
    pub pad_1: [u8; 7],
    pub storage_: [i8; 32],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LazyInstanceImpl_8e6d {
    pub once_: atomic_u8,
    pub pad_1: [u8; 7],
    pub storage_: [i8; 24],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LazyInstanceImpl_2e52 {
    pub once_: atomic_u8,
    pub pad_1: [u8; 7],
    pub storage_: [i8; 24],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LazyInstanceImpl_UnitFactory_8ed1 {
    pub once_: atomic_u8,
    pub pad_1: [u8; 7],
    pub storage_: [i8; 32],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LazyInstanceImpl_ICStats_713d {
    pub once_: atomic_u8,
    pub pad_1: [u8; 7],
    pub storage_: [i8; 128],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LazyInstanceImpl_cbaa {
    pub once_: atomic_u8,
    pub pad_1: [u8; 7],
    pub storage_: [i8; 24],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LazyInstanceImpl_5e58 {
    pub once_: atomic_u8,
    pub pad_1: [u8; 7],
    pub storage_: [i8; 24],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LazyInstanceImpl_82f4 {
    pub once_: atomic_u8,
    pub pad_1: [u8; 7],
    pub storage_: [i8; 24],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LazyInstanceImpl_0828 {
    pub once_: atomic_u8,
    pub pad_1: [u8; 7],
    pub storage_: [i8; 24],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LazyInstanceImpl_AvailableLocales_56a3 {
    pub once_: atomic_u8,
    pub pad_1: [u8; 7],
    pub storage_: [i8; 24],
}

impl LazyInstanceImpl_ae3c {
    #[inline]
    pub unsafe fn InitInstance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait_vector_HeapBase_ptr::InitStorageUsingTrait_7eab(storage as *mut [i8; 24]);
    }
}

impl LazyRecursiveMutex {
    #[inline]
    pub unsafe fn InitInstance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait_RecursiveMutex::InitStorageUsingTrait_55e4(storage as *mut [i8; 16]);
    }
}

impl LazyInstanceImpl_7b35 {
    #[inline]
    pub unsafe fn InitInstance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait_ResourceAvailableCurrencies::InitStorageUsingTrait_59b2(
            storage as *mut [i8; 24],
        );
    }
}

impl LazyInstanceImpl_CalendarCache_b747 {
    #[inline]
    pub unsafe fn InitInstance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait_CalendarCache::InitStorageUsingTrait_3b4a(storage as *mut [i8; 312]);
    }
}

impl LazyInstanceImpl_1469 {
    #[inline]
    pub unsafe fn InitInstance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait_CollatorAvailableLocales::InitStorageUsingTrait_771c(storage as *mut [i8; 32]);
    }
}

impl LazyInstanceImpl_DateFormatCache_9311 {
    #[inline]
    pub unsafe fn InitInstance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait_DateFormatCache::InitStorageUsingTrait_7e9c(storage as *mut [i8; 312]);
    }
}

impl LazyInstanceImpl_3948 {
    #[inline]
    pub unsafe fn InitInstance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait_DateTimePatternGeneratorCache::InitStorageUsingTrait_8298(
            storage as *mut [i8; 312],
        );
    }
}

impl LazyInstanceImpl_Pattern_09c6 {
    #[inline]
    pub unsafe fn InitInstance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait_Pattern::InitStorageUsingTrait_H11Trait(storage as *mut [i8; 32]);
    }
}

impl LazyInstanceImpl_Pattern_931b {
    #[inline]
    pub unsafe fn InitInstance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait_Pattern::InitStorageUsingTrait_H12Trait(storage as *mut [i8; 32]);
    }
}

impl LazyInstanceImpl_Pattern_6f6d {
    #[inline]
    pub unsafe fn InitInstance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait_Pattern::InitStorageUsingTrait_H23Trait(storage as *mut [i8; 32]);
    }
}

impl LazyInstanceImpl_Pattern_37b9 {
    #[inline]
    pub unsafe fn InitInstance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait_Pattern::InitStorageUsingTrait_H24Trait(storage as *mut [i8; 32]);
    }
}

impl LazyInstanceImpl_Pattern_64a7 {
    #[inline]
    pub unsafe fn InitInstance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait_Pattern::InitStorageUsingTrait_HDefaultTrait(storage as *mut [i8; 32]);
    }
}

impl LazyInstanceImpl_PatternItems_025c {
    #[inline]
    pub unsafe fn InitInstance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait_PatternItems::InitStorageUsingTrait_bdd9(storage as *mut [i8; 32]);
    }
}

impl LazyInstanceImpl_8e6d {
    #[inline]
    pub unsafe fn InitInstance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait_PluralRulesAvailableLocales::InitStorageUsingTrait_06b4(
            storage as *mut [i8; 24],
        );
    }
}

impl LazyInstanceImpl_2e52 {
    #[inline]
    pub unsafe fn InitInstance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait_SpecialTimeZoneMap::InitStorageUsingTrait_bb6a(storage as *mut [i8; 24]);
    }
}

impl LazyInstanceImpl_UnitFactory_8ed1 {
    #[inline]
    pub unsafe fn InitInstance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait_UnitFactory::InitStorageUsingTrait_7379(storage as *mut [i8; 32]);
    }
}

impl LazyInstanceImpl_ICStats_713d {
    #[inline]
    pub unsafe fn InitInstance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait_ICStats::InitStorageUsingTrait_DefaultConstructTrait_ICStats(
            storage as *mut [i8; 128],
        );
    }
}

impl LazyInstanceImpl_5e58 {
    #[inline]
    pub unsafe fn InitInstance(storage: *mut rt::c_void) {
        base_StaticallyAllocatedInstanceTrait_AvailableLocales_CheckCalendar_81d81::InitStorageUsingTrait_9890(
            storage as *mut [i8; 24],
        );
    }
}

impl LazyInstanceImpl_cbaa {
    #[inline]
    pub unsafe fn InitInstance(storage: *mut rt::c_void) {
        base_StaticallyAllocatedInstanceTrait_AvailableLocales_CheckCalendar_cf2e8::InitStorageUsingTrait_c20b(
            storage as *mut [i8; 24],
        );
    }
}

impl LazyInstanceImpl_82f4 {
    #[inline]
    pub unsafe fn InitInstance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait_60c1::InitStorageUsingTrait_e234(storage as *mut [i8; 24]);
    }
}

impl LazyInstanceImpl_0828 {
    #[inline]
    pub unsafe fn InitInstance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait_ac7a::InitStorageUsingTrait_f765(storage as *mut [i8; 24]);
    }
}

impl LazyInstanceImpl_AvailableLocales_56a3 {
    #[inline]
    pub unsafe fn InitInstance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait_AvailableLocales::InitStorageUsingTrait_4400(storage as *mut [i8; 24]);
    }
}

impl LazyInstanceImpl_ae3c {
    #[inline]
    pub unsafe fn Init(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::InitInstance),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }
}

impl LazyRecursiveMutex {
    #[inline]
    pub unsafe fn Init(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::InitInstance),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl_7b35 {
    #[inline]
    pub unsafe fn Init(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::InitInstance),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl_CalendarCache_b747 {
    #[inline]
    pub unsafe fn Init(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::InitInstance),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl_1469 {
    #[inline]
    pub unsafe fn Init(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::InitInstance),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl_DateFormatCache_9311 {
    #[inline]
    pub unsafe fn Init(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::InitInstance),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl_3948 {
    #[inline]
    pub unsafe fn Init(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::InitInstance),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl_Pattern_09c6 {
    #[inline]
    pub unsafe fn Init(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::InitInstance),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl_Pattern_931b {
    #[inline]
    pub unsafe fn Init(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::InitInstance),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl_Pattern_6f6d {
    #[inline]
    pub unsafe fn Init(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::InitInstance),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl_Pattern_37b9 {
    #[inline]
    pub unsafe fn Init(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::InitInstance),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl_Pattern_64a7 {
    #[inline]
    pub unsafe fn Init(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::InitInstance),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl_PatternItems_025c {
    #[inline]
    pub unsafe fn Init(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::InitInstance),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl_8e6d {
    #[inline]
    pub unsafe fn Init(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::InitInstance),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl_2e52 {
    #[inline]
    pub unsafe fn Init(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::InitInstance),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl_UnitFactory_8ed1 {
    #[inline]
    pub unsafe fn Init(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::InitInstance),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl_ICStats_713d {
    #[inline]
    pub unsafe fn Init(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::InitInstance),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl_cbaa {
    #[inline]
    pub unsafe fn Init(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::InitInstance),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl_5e58 {
    #[inline]
    pub unsafe fn Init(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::InitInstance),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl_82f4 {
    #[inline]
    pub unsafe fn Init(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::InitInstance),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl_0828 {
    #[inline]
    pub unsafe fn Init(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::InitInstance),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl_AvailableLocales_56a3 {
    #[inline]
    pub unsafe fn Init(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::InitInstance),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl_ae3c {
    #[inline]
    pub unsafe fn Pointer(this: *mut Self) -> *mut vector_HeapBase_ptr {
        Self::Init(this);
        StaticallyAllocatedInstanceTrait_vector_HeapBase_ptr::MutableInstance(&raw mut (*this).storage_)
    }
}

impl LazyRecursiveMutex {
    #[inline]
    pub unsafe fn Pointer(this: *mut Self) -> *mut RecursiveMutex {
        Self::Init(this);
        StaticallyAllocatedInstanceTrait_RecursiveMutex::MutableInstance(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_7b35 {
    #[inline]
    pub unsafe fn Pointer(this: *mut Self) -> *mut ResourceAvailableCurrencies {
        Self::Init(this);
        StaticallyAllocatedInstanceTrait_ResourceAvailableCurrencies::MutableInstance(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_CalendarCache_b747 {
    #[inline]
    pub unsafe fn Pointer(this: *mut Self) -> *mut CalendarCache {
        Self::Init(this);
        StaticallyAllocatedInstanceTrait_CalendarCache::MutableInstance(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_1469 {
    #[inline]
    pub unsafe fn Pointer(this: *mut Self) -> *mut CollatorAvailableLocales {
        Self::Init(this);
        StaticallyAllocatedInstanceTrait_CollatorAvailableLocales::MutableInstance(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_DateFormatCache_9311 {
    #[inline]
    pub unsafe fn Pointer(this: *mut Self) -> *mut DateFormatCache {
        Self::Init(this);
        StaticallyAllocatedInstanceTrait_DateFormatCache::MutableInstance(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_3948 {
    #[inline]
    pub unsafe fn Pointer(this: *mut Self) -> *mut DateTimePatternGeneratorCache {
        Self::Init(this);
        StaticallyAllocatedInstanceTrait_DateTimePatternGeneratorCache::MutableInstance(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_Pattern_09c6 {
    #[inline]
    pub unsafe fn Pointer(this: *mut Self) -> *mut Pattern {
        Self::Init(this);
        StaticallyAllocatedInstanceTrait_Pattern::MutableInstance(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_Pattern_931b {
    #[inline]
    pub unsafe fn Pointer(this: *mut Self) -> *mut Pattern {
        Self::Init(this);
        StaticallyAllocatedInstanceTrait_Pattern::MutableInstance(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_Pattern_6f6d {
    #[inline]
    pub unsafe fn Pointer(this: *mut Self) -> *mut Pattern {
        Self::Init(this);
        StaticallyAllocatedInstanceTrait_Pattern::MutableInstance(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_Pattern_37b9 {
    #[inline]
    pub unsafe fn Pointer(this: *mut Self) -> *mut Pattern {
        Self::Init(this);
        StaticallyAllocatedInstanceTrait_Pattern::MutableInstance(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_Pattern_64a7 {
    #[inline]
    pub unsafe fn Pointer(this: *mut Self) -> *mut Pattern {
        Self::Init(this);
        StaticallyAllocatedInstanceTrait_Pattern::MutableInstance(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_PatternItems_025c {
    #[inline]
    pub unsafe fn Pointer(this: *mut Self) -> *mut PatternItems {
        Self::Init(this);
        StaticallyAllocatedInstanceTrait_PatternItems::MutableInstance(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_8e6d {
    #[inline]
    pub unsafe fn Pointer(this: *mut Self) -> *mut PluralRulesAvailableLocales {
        Self::Init(this);
        StaticallyAllocatedInstanceTrait_PluralRulesAvailableLocales::MutableInstance(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_2e52 {
    #[inline]
    pub unsafe fn Pointer(this: *mut Self) -> *mut SpecialTimeZoneMap {
        Self::Init(this);
        StaticallyAllocatedInstanceTrait_SpecialTimeZoneMap::MutableInstance(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_UnitFactory_8ed1 {
    #[inline]
    pub unsafe fn Pointer(this: *mut Self) -> *mut UnitFactory {
        Self::Init(this);
        StaticallyAllocatedInstanceTrait_UnitFactory::MutableInstance(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_ICStats_713d {
    #[inline]
    pub unsafe fn Pointer(this: *mut Self) -> *mut ICStats {
        Self::Init(this);
        StaticallyAllocatedInstanceTrait_ICStats::MutableInstance(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_cbaa {
    #[inline]
    pub unsafe fn Pointer(this: *mut Self) -> *mut internal_Intl_AvailableLocales_CheckCalendar_ac9fb {
        Self::Init(this);
        base_StaticallyAllocatedInstanceTrait_AvailableLocales_CheckCalendar_cf2e8::MutableInstance(
            &raw mut (*this).storage_,
        )
    }
}

impl LazyInstanceImpl_5e58 {
    #[inline]
    pub unsafe fn Pointer(this: *mut Self) -> *mut internal_Intl_AvailableLocales_CheckCalendar_49476 {
        Self::Init(this);
        base_StaticallyAllocatedInstanceTrait_AvailableLocales_CheckCalendar_81d81::MutableInstance(
            &raw mut (*this).storage_,
        )
    }
}

impl LazyInstanceImpl_82f4 {
    #[inline]
    pub unsafe fn Pointer(this: *mut Self) -> *mut Intl_AvailableLocales_CheckListPattern {
        Self::Init(this);
        StaticallyAllocatedInstanceTrait_60c1::MutableInstance(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_0828 {
    #[inline]
    pub unsafe fn Pointer(this: *mut Self) -> *mut Intl_AvailableLocales_CheckNumberElements {
        Self::Init(this);
        StaticallyAllocatedInstanceTrait_ac7a::MutableInstance(&raw mut (*this).storage_)
    }
}

impl LazyInstanceImpl_AvailableLocales_56a3 {
    #[inline]
    pub unsafe fn Pointer(this: *mut Self) -> *mut Intl_AvailableLocales {
        Self::Init(this);
        StaticallyAllocatedInstanceTrait_AvailableLocales::MutableInstance(&raw mut (*this).storage_)
    }
}

// LeakyObject<T> wraps an object of type T, which is initialized in the
// constructor but never destructed. Thus LeakyObject<T> is trivially
// destructible and can be used in static (lazily initialized) variables.
#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_NoopListener {
    pub storage_: [i8; 8],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_const_TypeCache {
    pub storage_: [i8; 696],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_CagedHeap {
    pub storage_: [i8; 40],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_YoungGenerationEnabler {
    pub storage_: [i8; 16],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_InstructionTable {
    pub storage_: [i8; 6144],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_WasmCompileControlsMap {
    pub storage_: [i8; 24],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_set_string_view {
    pub storage_: [i8; 24],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_785b {
    pub storage_: [i8; 40],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_dc6b {
    pub storage_: [i8; 40],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_TracingController {
    pub storage_: [i8; 8],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_PageAllocator {
    pub storage_: [i8; 24],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_RecursiveMutex {
    pub storage_: [i8; 16],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_VirtualAddressSpace {
    pub storage_: [i8; 48],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_ArchDefaultRegisterConfiguration {
    pub storage_: [i8; 480],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_CpuProfilersManager {
    pub storage_: [i8; 48],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_GlobalBackingStoreRegistryImpl {
    pub storage_: [i8; 48],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_PageAllocatorInitializer {
    pub storage_: [i8; 8],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_BasicBlockProfiler {
    pub storage_: [i8; 32],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_BuiltinsCallGraph {
    pub storage_: [i8; 48],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_CodeEntry {
    pub storage_: [i8; 80],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_CodeRangeAddressHint {
    pub storage_: [i8; 48],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_FutexWaitList {
    pub storage_: [i8; 520],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_Sandbox {
    pub storage_: [i8; 104],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_CommonOperatorGlobalCache {
    pub storage_: [i8; 6184],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_JSOperatorGlobalCache {
    pub storage_: [i8; 1656],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_MachineOperatorGlobalCache {
    pub storage_: [i8; 43728],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_SimplifiedOperatorGlobalCache {
    pub storage_: [i8; 21160],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_BytecodePeepholeSequences {
    pub storage_: [i8; 144],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_WasmCodePointerTable {
    pub storage_: [i8; 80],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_WasmTracesForTesting {
    pub storage_: [i8; 56],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_SamplerManager {
    pub storage_: [i8; 48],
}

impl LeakyObject_NoopListener {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        rt::new_at(
            &raw mut (*this).storage_ as *mut __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener,
            __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener::new(),
        );
    }
}

impl LeakyObject_const_TypeCache {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut TypeCache;
        TypeCache::ctor(p_1);
        p_1 as *const TypeCache;
    }
}

impl LeakyObject_CagedHeap {
    #[inline]
    pub unsafe fn ctor_PageAllocator_ref_usize_ref(this: *mut Self, args: *mut PageAllocator, args_2: usize) {
        let p_1 = &raw mut (*this).storage_ as *mut CagedHeap;
        CagedHeap::ctor(p_1, args, args_2);
        p_1;
    }
}

impl LeakyObject_YoungGenerationEnabler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut YoungGenerationEnabler;
        *p_1 = rt::zeroed!(YoungGenerationEnabler);
        YoungGenerationEnabler::ctor(p_1);
        p_1;
    }
}

impl LeakyObject_InstructionTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut InstructionTable;
        InstructionTable::ctor(p_1);
        p_1;
    }
}

impl LeakyObject_WasmCompileControlsMap {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut WasmCompileControlsMap;
        WasmCompileControlsMap::ctor(p_1);
        p_1;
    }
}

impl LeakyObject_set_string_view {
    #[inline]
    pub unsafe fn ctor_initializer_list_string_view(this: *mut Self, args: initializer_list_string_view) {
        let p_1 = &raw mut (*this).storage_ as *mut set_string_view;
        set_string_view::ctor(p_1, args, rt::zeroed!(less_string_view));
        p_1;
    }
}

impl LeakyObject_785b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        rt::new_at(
            &raw mut (*this).storage_ as *mut unordered_map_string_InstanceType,
            unordered_map_string_InstanceType::new(),
        );
    }
}

impl LeakyObject_dc6b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        rt::new_at(
            &raw mut (*this).storage_ as *mut unordered_map_InstanceType_fa78,
            unordered_map_InstanceType_fa78::new(),
        );
    }
}

impl LeakyObject_TracingController {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        rt::new_at(&raw mut (*this).storage_ as *mut TracingController, TracingController::new());
    }
}

impl LeakyObject_PageAllocator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut crate::src::base::page_allocator::PageAllocator;
        crate::src::base::page_allocator::PageAllocator::ctor(p_1);
        p_1;
    }
}

impl LeakyObject_RecursiveMutex {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut RecursiveMutex;
        *p_1 = rt::zeroed!(RecursiveMutex);
        RecursiveMutex::ctor(p_1);
        p_1;
    }
}

impl LeakyObject_VirtualAddressSpace {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut VirtualAddressSpace;
        VirtualAddressSpace::ctor(p_1);
        p_1;
    }
}

impl LeakyObject_ArchDefaultRegisterConfiguration {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut ArchDefaultRegisterConfiguration;
        ArchDefaultRegisterConfiguration::ctor(p_1);
        p_1;
    }
}

impl LeakyObject_CpuProfilersManager {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut CpuProfilersManager;
        *p_1 = rt::zeroed!(CpuProfilersManager);
        CpuProfilersManager::ctor(p_1);
        p_1;
    }
}

impl LeakyObject_GlobalBackingStoreRegistryImpl {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut GlobalBackingStoreRegistryImpl;
        *p_1 = rt::zeroed!(GlobalBackingStoreRegistryImpl);
        GlobalBackingStoreRegistryImpl::ctor(p_1);
        p_1;
    }
}

impl LeakyObject_PageAllocatorInitializer {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        rt::new_at(&raw mut (*this).storage_ as *mut PageAllocatorInitializer, PageAllocatorInitializer::new());
    }
}

impl LeakyObject_BasicBlockProfiler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut BasicBlockProfiler;
        *p_1 = rt::zeroed!(BasicBlockProfiler);
        BasicBlockProfiler::ctor(p_1);
        p_1;
    }
}

impl LeakyObject_BuiltinsCallGraph {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut BuiltinsCallGraph;
        BuiltinsCallGraph::ctor(p_1);
        p_1;
    }
}

impl LeakyObject_CodeEntry {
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
                unique_ptr_SourcePositionTable::new_9c4c(std::ptr::null_mut::<rt::c_void>()),
                *args_6,
                *args_7,
            ),
        );
    }
}

impl LeakyObject_CodeRangeAddressHint {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut CodeRangeAddressHint;
        *p_1 = rt::zeroed!(CodeRangeAddressHint);
        CodeRangeAddressHint::ctor(p_1);
        p_1;
    }
}

impl LeakyObject_FutexWaitList {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut FutexWaitList;
        *p_1 = rt::zeroed!(FutexWaitList);
        FutexWaitList::ctor(p_1);
        p_1;
    }
}

impl LeakyObject_Sandbox {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { rt::new_at(&raw mut (*this).storage_ as *mut Sandbox, Sandbox::new()); }
}

impl LeakyObject_CommonOperatorGlobalCache {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut CommonOperatorGlobalCache;
        *p_1 = rt::zeroed!(CommonOperatorGlobalCache);
        CommonOperatorGlobalCache::ctor(p_1);
        p_1;
    }
}

impl LeakyObject_JSOperatorGlobalCache {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut JSOperatorGlobalCache;
        *p_1 = rt::zeroed!(JSOperatorGlobalCache);
        JSOperatorGlobalCache::ctor(p_1);
        p_1;
    }
}

impl LeakyObject_MachineOperatorGlobalCache {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut MachineOperatorGlobalCache;
        *p_1 = rt::zeroed!(MachineOperatorGlobalCache);
        MachineOperatorGlobalCache::ctor(p_1);
        p_1;
    }
}

impl LeakyObject_SimplifiedOperatorGlobalCache {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut SimplifiedOperatorGlobalCache;
        *p_1 = rt::zeroed!(SimplifiedOperatorGlobalCache);
        SimplifiedOperatorGlobalCache::ctor(p_1);
        p_1;
    }
}

impl LeakyObject_BytecodePeepholeSequences {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut BytecodePeepholeSequences;
        BytecodePeepholeSequences::ctor(p_1);
        p_1;
    }
}

impl LeakyObject_WasmCodePointerTable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut WasmCodePointerTable;
        *p_1 = rt::zeroed!(WasmCodePointerTable);
        WasmCodePointerTable::ctor(p_1);
        p_1;
    }
}

impl LeakyObject_WasmTracesForTesting {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        rt::new_at(&raw mut (*this).storage_ as *mut WasmTracesForTesting, WasmTracesForTesting::new());
    }
}

impl LeakyObject_SamplerManager {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        rt::new_at(&raw mut (*this).storage_ as *mut SamplerManager, SamplerManager::new());
    }
}

impl LeakyObject_NoopListener {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener {
        &raw mut (*this).storage_ as *mut __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener
    }
}

impl LeakyObject_const_TypeCache {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *const TypeCache { &raw mut (*this).storage_ as *const TypeCache }
}

impl LeakyObject_YoungGenerationEnabler {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut YoungGenerationEnabler {
        &raw mut (*this).storage_ as *mut YoungGenerationEnabler
    }
}

impl LeakyObject_InstructionTable {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut InstructionTable { &raw mut (*this).storage_ as *mut InstructionTable }
}

impl LeakyObject_WasmCompileControlsMap {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut WasmCompileControlsMap {
        &raw mut (*this).storage_ as *mut WasmCompileControlsMap
    }
}

impl LeakyObject_set_string_view {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut set_string_view { &raw mut (*this).storage_ as *mut set_string_view }
}

impl LeakyObject_785b {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut unordered_map_string_InstanceType {
        &raw mut (*this).storage_ as *mut unordered_map_string_InstanceType
    }
}

impl LeakyObject_dc6b {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut unordered_map_InstanceType_fa78 {
        &raw mut (*this).storage_ as *mut unordered_map_InstanceType_fa78
    }
}

impl LeakyObject_TracingController {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut TracingController { &raw mut (*this).storage_ as *mut TracingController }
}

impl LeakyObject_PageAllocator {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut crate::src::base::page_allocator::PageAllocator {
        &raw mut (*this).storage_ as *mut crate::src::base::page_allocator::PageAllocator
    }
}

impl LeakyObject_RecursiveMutex {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut RecursiveMutex { &raw mut (*this).storage_ as *mut RecursiveMutex }
}

impl LeakyObject_VirtualAddressSpace {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut VirtualAddressSpace {
        &raw mut (*this).storage_ as *mut VirtualAddressSpace
    }
}

impl LeakyObject_ArchDefaultRegisterConfiguration {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut ArchDefaultRegisterConfiguration {
        &raw mut (*this).storage_ as *mut ArchDefaultRegisterConfiguration
    }
}

impl LeakyObject_CpuProfilersManager {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut CpuProfilersManager {
        &raw mut (*this).storage_ as *mut CpuProfilersManager
    }
}

impl LeakyObject_GlobalBackingStoreRegistryImpl {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut GlobalBackingStoreRegistryImpl {
        &raw mut (*this).storage_ as *mut GlobalBackingStoreRegistryImpl
    }
}

impl LeakyObject_PageAllocatorInitializer {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut PageAllocatorInitializer {
        &raw mut (*this).storage_ as *mut PageAllocatorInitializer
    }
}

impl LeakyObject_BasicBlockProfiler {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut BasicBlockProfiler {
        &raw mut (*this).storage_ as *mut BasicBlockProfiler
    }
}

impl LeakyObject_BuiltinsCallGraph {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut BuiltinsCallGraph { &raw mut (*this).storage_ as *mut BuiltinsCallGraph }
}

impl LeakyObject_CodeEntry {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut CodeEntry { &raw mut (*this).storage_ as *mut CodeEntry }
}

impl LeakyObject_CodeRangeAddressHint {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut CodeRangeAddressHint {
        &raw mut (*this).storage_ as *mut CodeRangeAddressHint
    }
}

impl LeakyObject_FutexWaitList {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut FutexWaitList { &raw mut (*this).storage_ as *mut FutexWaitList }
}

impl LeakyObject_Sandbox {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Sandbox { &raw mut (*this).storage_ as *mut Sandbox }
}

impl LeakyObject_CommonOperatorGlobalCache {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut CommonOperatorGlobalCache {
        &raw mut (*this).storage_ as *mut CommonOperatorGlobalCache
    }
}

impl LeakyObject_JSOperatorGlobalCache {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut JSOperatorGlobalCache {
        &raw mut (*this).storage_ as *mut JSOperatorGlobalCache
    }
}

impl LeakyObject_MachineOperatorGlobalCache {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut MachineOperatorGlobalCache {
        &raw mut (*this).storage_ as *mut MachineOperatorGlobalCache
    }
}

impl LeakyObject_SimplifiedOperatorGlobalCache {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut SimplifiedOperatorGlobalCache {
        &raw mut (*this).storage_ as *mut SimplifiedOperatorGlobalCache
    }
}

impl LeakyObject_BytecodePeepholeSequences {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut BytecodePeepholeSequences {
        &raw mut (*this).storage_ as *mut BytecodePeepholeSequences
    }
}

impl LeakyObject_WasmCodePointerTable {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut WasmCodePointerTable {
        &raw mut (*this).storage_ as *mut WasmCodePointerTable
    }
}

impl LeakyObject_WasmTracesForTesting {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut WasmTracesForTesting {
        &raw mut (*this).storage_ as *mut WasmTracesForTesting
    }
}

impl LeakyObject_SamplerManager {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut SamplerManager { &raw mut (*this).storage_ as *mut SamplerManager }
}
