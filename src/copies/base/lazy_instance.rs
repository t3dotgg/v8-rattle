// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/lazy-instance.h

use crate::include::v8_platform::PageAllocator;
use crate::lib::functional::less;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::WasmCompileControlsMap;
use crate::lib::memory::unique_ptr;
use crate::lib::set::SetStringView;
use crate::lib::string_view::string_view;
use crate::src::base::page_allocator;
use crate::src::base::lazy_instance::{
    DefaultConstructTrait, LazyInstanceImpl, LazyInstanceImplCheckCalendar, LazyInstanceImplCheckCalendar_2,
    LazyInstanceImplCheckListPattern, LazyInstanceImplCheckNumberElements, LazyInstanceImplHeapBase,
    LazyInstanceImplSkipResourceCheck, LazyRecursiveMutex, LeakyObject, ThreadSafeInitOnceTrait,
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
use crate::src::logging::code_events::CodeTag;
use crate::src::objects::backing_store::GlobalBackingStoreRegistryImpl;
use crate::src::objects::intl_objects::ResourceAvailableCurrencies;
use crate::src::objects::js_collator::CollatorAvailableLocales;
use crate::src::objects::js_date_time_format::{
    CalendarCache, DateFormatCache, DateTimePatternGeneratorCache, H11Trait, H12Trait, H23Trait, H24Trait,
    HDefaultTrait, Pattern, PatternItems, SpecialTimeZoneMap,
};
use crate::src::objects::js_number_format::UnitFactory;
use crate::src::objects::js_plural_rules::PluralRulesAvailableLocales;
use crate::src::profiler::cpu_profiler::CpuProfilersManager;
use crate::src::profiler::profile_generator::{CodeEntry, CodeEntryCodeType, LineAndColumn};
use crate::src::regexp::regexp_bytecode_peephole::BytecodePeepholeSequences;
use crate::src::wasm::wasm_code_pointer_table::WasmCodePointerTable;
use rt::{Place as _, Ptr, Text as _};

impl DefaultConstructTrait<RecursiveMutex> {
    /// Constructs the provided object which was already allocated.
    #[inline]
    pub unsafe fn construct_recursive_mutex(allocated_ptr: Ptr<rt::c_void>) {
        let p = allocated_ptr.cast::<RecursiveMutex>();
        *p.m() = rt::zeroed!(RecursiveMutex);
        p.construct();
    }
}

impl DefaultConstructTrait<CalendarCache> {
    #[inline]
    pub unsafe fn construct_calendar_cache(allocated_ptr: Ptr<rt::c_void>) {
        let p = allocated_ptr.cast::<CalendarCache>();
        *p.m() = rt::zeroed!(CalendarCache);
        p.construct();
    }
}

impl DefaultConstructTrait<CollatorAvailableLocales> {
    #[inline]
    pub unsafe fn construct_collator_available_locales(allocated_ptr: Ptr<rt::c_void>) {
        allocated_ptr.cast::<CollatorAvailableLocales>().construct();
    }
}

impl DefaultConstructTrait<DateFormatCache> {
    #[inline]
    pub unsafe fn construct_date_format_cache(allocated_ptr: Ptr<rt::c_void>) {
        let p = allocated_ptr.cast::<DateFormatCache>();
        *p.m() = rt::zeroed!(DateFormatCache);
        p.construct();
    }
}

impl DefaultConstructTrait<DateTimePatternGeneratorCache> {
    #[inline]
    pub unsafe fn construct_date_time_pattern_generator_cache(allocated_ptr: Ptr<rt::c_void>) {
        let p = allocated_ptr.cast::<DateTimePatternGeneratorCache>();
        *p.m() = rt::zeroed!(DateTimePatternGeneratorCache);
        p.construct();
    }
}

impl DefaultConstructTrait<PluralRulesAvailableLocales> {
    #[inline]
    pub unsafe fn construct_plural_rules_available_locales(allocated_ptr: Ptr<rt::c_void>) {
        allocated_ptr.cast::<PluralRulesAvailableLocales>().construct();
    }
}

impl DefaultConstructTrait<SpecialTimeZoneMap> {
    #[inline]
    pub unsafe fn construct_special_time_zone_map(allocated_ptr: Ptr<rt::c_void>) {
        allocated_ptr.cast::<SpecialTimeZoneMap>().construct();
    }
}

impl DefaultConstructTrait<UnitFactory> {
    #[inline]
    pub unsafe fn construct_unit_factory(allocated_ptr: Ptr<rt::c_void>) {
        allocated_ptr.cast::<UnitFactory>().construct();
    }
}

impl DefaultConstructTrait<ICStats> {
    #[inline]
    pub unsafe fn construct_ic_stats(allocated_ptr: Ptr<rt::c_void>) { allocated_ptr.cast::<ICStats>().construct(); }
}

#[cfg(not(feature = "libv8.so"))]
impl LazyInstanceImplHeapBase {
    pub unsafe fn init_instance_plain(p0: *mut rt::c_void) { Self::init_instance::<24>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_plain), self.storage.p().cast());
    }
}

#[cfg(not(feature = "libv8.so"))]
impl LazyRecursiveMutex {
    pub unsafe fn init_instance_plain(p0: *mut rt::c_void) { Self::init_instance::<16>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_plain), self.storage.p().cast());
    }
}

#[cfg(not(feature = "libv8.so"))]
impl LazyInstanceImpl<ResourceAvailableCurrencies, DefaultConstructTrait<ResourceAvailableCurrencies>> {
    pub unsafe fn init_instance_plain(p0: *mut rt::c_void) { Self::init_instance::<24>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_plain), self.storage.p().cast());
    }
}

#[cfg(not(feature = "libv8.so"))]
impl LazyInstanceImpl<CalendarCache, DefaultConstructTrait<CalendarCache>> {
    pub unsafe fn init_instance_plain(p0: *mut rt::c_void) { Self::init_instance::<312>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_plain), self.storage.p().cast());
    }
}

#[cfg(not(feature = "libv8.so"))]
impl LazyInstanceImpl<CollatorAvailableLocales, DefaultConstructTrait<CollatorAvailableLocales>> {
    pub unsafe fn init_instance_plain(p0: *mut rt::c_void) { Self::init_instance::<32>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_plain), self.storage.p().cast());
    }
}

#[cfg(not(feature = "libv8.so"))]
impl LazyInstanceImpl<DateFormatCache, DefaultConstructTrait<DateFormatCache>> {
    pub unsafe fn init_instance_plain(p0: *mut rt::c_void) { Self::init_instance::<312>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_plain), self.storage.p().cast());
    }
}

#[cfg(not(feature = "libv8.so"))]
impl LazyInstanceImpl<DateTimePatternGeneratorCache, DefaultConstructTrait<DateTimePatternGeneratorCache>> {
    pub unsafe fn init_instance_plain(p0: *mut rt::c_void) { Self::init_instance::<312>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_plain), self.storage.p().cast());
    }
}

#[cfg(not(feature = "libv8.so"))]
impl LazyInstanceImpl<Pattern, H11Trait> {
    pub unsafe fn init_instance_plain(p0: *mut rt::c_void) { Self::init_instance::<32>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_plain), self.storage.p().cast());
    }
}

#[cfg(not(feature = "libv8.so"))]
impl LazyInstanceImpl<Pattern, H12Trait> {
    pub unsafe fn init_instance_plain(p0: *mut rt::c_void) { Self::init_instance::<32>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_plain), self.storage.p().cast());
    }
}

#[cfg(not(feature = "libv8.so"))]
impl LazyInstanceImpl<Pattern, H23Trait> {
    pub unsafe fn init_instance_plain(p0: *mut rt::c_void) { Self::init_instance::<32>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_plain), self.storage.p().cast());
    }
}

#[cfg(not(feature = "libv8.so"))]
impl LazyInstanceImpl<Pattern, H24Trait> {
    pub unsafe fn init_instance_plain(p0: *mut rt::c_void) { Self::init_instance::<32>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_plain), self.storage.p().cast());
    }
}

#[cfg(not(feature = "libv8.so"))]
impl LazyInstanceImpl<Pattern, HDefaultTrait> {
    pub unsafe fn init_instance_plain(p0: *mut rt::c_void) { Self::init_instance::<32>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_plain), self.storage.p().cast());
    }
}

#[cfg(not(feature = "libv8.so"))]
impl LazyInstanceImpl<PatternItems, DefaultConstructTrait<PatternItems>> {
    pub unsafe fn init_instance_plain(p0: *mut rt::c_void) { Self::init_instance::<32>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_plain), self.storage.p().cast());
    }
}

#[cfg(not(feature = "libv8.so"))]
impl LazyInstanceImpl<PluralRulesAvailableLocales, DefaultConstructTrait<PluralRulesAvailableLocales>> {
    pub unsafe fn init_instance_plain(p0: *mut rt::c_void) { Self::init_instance::<24>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_plain), self.storage.p().cast());
    }
}

#[cfg(not(feature = "libv8.so"))]
impl LazyInstanceImpl<SpecialTimeZoneMap, DefaultConstructTrait<SpecialTimeZoneMap>> {
    pub unsafe fn init_instance_plain(p0: *mut rt::c_void) { Self::init_instance::<24>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_plain), self.storage.p().cast());
    }
}

#[cfg(not(feature = "libv8.so"))]
impl LazyInstanceImpl<UnitFactory, DefaultConstructTrait<UnitFactory>> {
    pub unsafe fn init_instance_plain(p0: *mut rt::c_void) { Self::init_instance::<32>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_plain), self.storage.p().cast());
    }
}

#[cfg(not(feature = "libv8.so"))]
impl LazyInstanceImpl<ICStats, DefaultConstructTrait<ICStats>> {
    pub unsafe fn init_instance_plain(p0: *mut rt::c_void) { Self::init_instance::<128>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_plain), self.storage.p().cast());
    }
}

#[cfg(not(feature = "libv8.so"))]
impl LazyInstanceImplCheckCalendar {
    pub unsafe fn init_instance_plain(p0: *mut rt::c_void) { Self::init_instance::<24>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_plain), self.storage.p().cast());
    }
}

#[cfg(not(feature = "libv8.so"))]
impl LazyInstanceImplCheckCalendar_2 {
    pub unsafe fn init_instance_plain(p0: *mut rt::c_void) { Self::init_instance::<24>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_plain), self.storage.p().cast());
    }
}

#[cfg(not(feature = "libv8.so"))]
impl LazyInstanceImplCheckListPattern {
    pub unsafe fn init_instance_plain(p0: *mut rt::c_void) { Self::init_instance::<24>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_plain), self.storage.p().cast());
    }
}

#[cfg(not(feature = "libv8.so"))]
impl LazyInstanceImplCheckNumberElements {
    pub unsafe fn init_instance_plain(p0: *mut rt::c_void) { Self::init_instance::<24>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_plain), self.storage.p().cast());
    }
}

#[cfg(not(feature = "libv8.so"))]
impl LazyInstanceImplSkipResourceCheck {
    pub unsafe fn init_instance_plain(p0: *mut rt::c_void) { Self::init_instance::<24>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_plain), self.storage.p().cast());
    }
}

impl LeakyObject<TypeCache> {
    #[inline]
    pub unsafe fn construct_type_cache(&self) { self.storage.p().cast::<TypeCache>().construct(); }
}

impl LeakyObject<CagedHeap> {
    #[inline]
    pub unsafe fn construct_page_allocator_ref(&self, args: Ptr<PageAllocator>, args_2: usize) {
        self.storage.p().cast::<CagedHeap>().construct(args, args_2);
    }
}

impl LeakyObject<YoungGenerationEnabler> {
    #[inline]
    pub unsafe fn construct_young_generation_enabler(&self) {
        let p = self.storage.p().cast::<YoungGenerationEnabler>();
        *p.m() = rt::zeroed!(YoungGenerationEnabler);
        p.construct();
    }
}

impl LeakyObject<InstructionTable> {
    #[inline]
    pub unsafe fn construct_instruction_table(&self) { self.storage.p().cast::<InstructionTable>().construct(); }
}

impl LeakyObject<WasmCompileControlsMap> {
    #[inline]
    pub unsafe fn construct_wasm_compile_controls_map(&self) {
        self.storage.p().cast::<WasmCompileControlsMap>().construct();
    }
}

impl LeakyObject<SetStringView> {
    #[inline]
    pub unsafe fn construct_from_string_view(&self, args: initializer_list<string_view>) {
        self.storage.p().cast::<SetStringView>().construct_with_il(args, rt::zeroed!(less<string_view>));
    }
}

impl LeakyObject<page_allocator::PageAllocator> {
    #[inline]
    pub unsafe fn construct_page_allocator(&self) {
        self.storage.p().cast::<page_allocator::PageAllocator>().construct();
    }
}

impl LeakyObject<RecursiveMutex> {
    #[inline]
    pub unsafe fn construct_recursive_mutex(&self) {
        let p = self.storage.p().cast::<RecursiveMutex>();
        *p.m() = rt::zeroed!(RecursiveMutex);
        p.construct();
    }
}

impl LeakyObject<VirtualAddressSpace> {
    #[inline]
    pub unsafe fn construct_virtual_address_space(&self) { self.storage.p().cast::<VirtualAddressSpace>().construct(); }
}

impl LeakyObject<ArchDefaultRegisterConfiguration> {
    #[inline]
    pub unsafe fn construct_arch_default_register_configuration(&self) {
        self.storage.p().cast::<ArchDefaultRegisterConfiguration>().construct();
    }
}

impl LeakyObject<CpuProfilersManager> {
    #[inline]
    pub unsafe fn construct_cpu_profilers_manager(&self) {
        let p = self.storage.p().cast::<CpuProfilersManager>();
        *p.m() = rt::zeroed!(CpuProfilersManager);
        p.construct();
    }
}

impl LeakyObject<GlobalBackingStoreRegistryImpl> {
    #[inline]
    pub unsafe fn construct_global_backing_store_registry_impl(&self) {
        let p = self.storage.p().cast::<GlobalBackingStoreRegistryImpl>();
        *p.m() = rt::zeroed!(GlobalBackingStoreRegistryImpl);
        p.construct();
    }
}

impl LeakyObject<BasicBlockProfiler> {
    #[inline]
    pub unsafe fn construct_basic_block_profiler(&self) {
        let p = self.storage.p().cast::<BasicBlockProfiler>();
        *p.m() = rt::zeroed!(BasicBlockProfiler);
        p.construct();
    }
}

impl LeakyObject<BuiltinsCallGraph> {
    #[inline]
    pub unsafe fn construct_builtins_call_graph(&self) { self.storage.p().cast::<BuiltinsCallGraph>().construct(); }
}

impl LeakyObject<CodeEntry> {
    #[inline]
    pub unsafe fn construct_code_tag(
        &self,
        args: CodeTag,
        args_2: Ptr<i8>,
        args_3: Ptr<i8>,
        args_4: LineAndColumn,
        args_5: Ptr<Ptr<rt::c_void>>,
        args_6: Ptr<bool>,
        args_7: Ptr<CodeEntryCodeType>,
    ) {
        rt::new_at(
            self.storage.p().cast::<CodeEntry>(),
            CodeEntry::new(args, args_2, args_3, args_4, unique_ptr::from_ptrrtcvoid(Ptr::null()), *args_6, *args_7),
        );
    }
}

impl LeakyObject<CodeRangeAddressHint> {
    #[inline]
    pub unsafe fn construct_code_range_address_hint(&self) {
        let p = self.storage.p().cast::<CodeRangeAddressHint>();
        *p.m() = rt::zeroed!(CodeRangeAddressHint);
        p.construct();
    }
}

impl LeakyObject<FutexWaitList> {
    #[inline]
    pub unsafe fn construct_futex_wait_list(&self) {
        let p = self.storage.p().cast::<FutexWaitList>();
        *p.m() = rt::zeroed!(FutexWaitList);
        p.construct();
    }
}

impl LeakyObject<CommonOperatorGlobalCache> {
    #[inline]
    pub unsafe fn construct_common_operator_global_cache(&self) {
        let p = self.storage.p().cast::<CommonOperatorGlobalCache>();
        *p.m() = rt::zeroed!(CommonOperatorGlobalCache);
        p.construct();
    }
}

impl LeakyObject<JSOperatorGlobalCache> {
    #[inline]
    pub unsafe fn construct_js_operator_global_cache(&self) {
        let p = self.storage.p().cast::<JSOperatorGlobalCache>();
        *p.m() = rt::zeroed!(JSOperatorGlobalCache);
        p.construct();
    }
}

impl LeakyObject<MachineOperatorGlobalCache> {
    #[inline]
    pub unsafe fn construct_machine_operator_global_cache(&self) {
        let p = self.storage.p().cast::<MachineOperatorGlobalCache>();
        *p.m() = rt::zeroed!(MachineOperatorGlobalCache);
        p.construct();
    }
}

impl LeakyObject<SimplifiedOperatorGlobalCache> {
    #[inline]
    pub unsafe fn construct_simplified_operator_global_cache(&self) {
        let p = self.storage.p().cast::<SimplifiedOperatorGlobalCache>();
        *p.m() = rt::zeroed!(SimplifiedOperatorGlobalCache);
        p.construct();
    }
}

impl LeakyObject<BytecodePeepholeSequences> {
    #[inline]
    pub unsafe fn construct_bytecode_peephole_sequences(&self) {
        self.storage.p().cast::<BytecodePeepholeSequences>().construct();
    }
}

impl LeakyObject<WasmCodePointerTable> {
    #[inline]
    pub unsafe fn construct_wasm_code_pointer_table(&self) {
        let p = self.storage.p().cast::<WasmCodePointerTable>();
        *p.m() = rt::zeroed!(WasmCodePointerTable);
        p.construct();
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/copies/base/lazy_instance.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
