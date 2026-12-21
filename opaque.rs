use crate::include::v8_platform::Task;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, allocator, default_delete, unique_ptr, weak_ptr};
use crate::lib::optional::optional;
use crate::lib::string::string;
use crate::lib::tuple::tuple;
use crate::lib::vector::vector;
use crate::src::base::small_map::{SmallMapMap, select_equal_key_equal_key};
use crate::src::base::synchronization_point_support::SyncPointState;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::probing::Hit;
#[cfg(feature = "shell")]
use crate::src::d8::d8::{ModuleType, Worker};
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::{Declarable, ExternMacro};
#[cfg(feature = "torque_base")]
use crate::src::torque::instance_type_generator::InstanceTypeTree;
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::SourceId;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::gc_tracer_unittest::GcHistogram;
#[cfg(feature = "unittests")]
use crate::test_::unittests::test_utils::CrashKeyStoreEntry;
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Debugger::Location;
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Protocol::Value;
#[cfg(feature = "v8")]
use crate::lib::bit_reference::__bit_iterator;
#[cfg(feature = "v8")]
use crate::lib::bitset::__bitset;
#[cfg(feature = "v8")]
use crate::lib::map::MapOpIndex;
#[cfg(feature = "v8")]
use crate::lib::optional::OptionalMoveBaseNativeModule;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::calendar;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::dtptngen::DateTimePatternGenerator;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::smpdtfmt::SimpleDateFormat;
#[cfg(feature = "v8")]
use crate::lib::unordered_map::UnorderedMapInspectedContext;
#[cfg(feature = "v8")]
use crate::lib::unordered_set::UnorderedSetHeapObject;
#[cfg(feature = "v8")]
use crate::src::codegen::label::Label;
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::CodeAssemblerVariableImpl;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::turbolev_graph_builder::GeneratorSplitEdge;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::flags::flags_impl::Flag;
#[cfg(feature = "v8")]
use crate::src::heap::base_page::BasePage;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::MutablePage;
#[cfg(feature = "v8")]
use crate::src::heap::slot_set::TypedSlots;
#[cfg(feature = "v8")]
use crate::src::inspector::injected_script::ProtocolPromiseHandler;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_console_message::V8ConsoleMessageStorage;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_agent_impl::DisassemblyCollectorImpl;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_generator::SlotKind;
#[cfg(feature = "v8")]
use crate::src::libsampler::sampler::Sampler;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::NodeBase;
#[cfg(feature = "v8")]
use crate::src::profiler::sampling_heap_profiler::{AllocationNode, SamplingHeapProfilerSample};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_bytecode_peephole::BytecodeSequenceNode;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_bytecodes::Bytecode;
#[cfg(feature = "v8")]
use crate::src::wasm::module_compiler::AsyncCompileJob;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_debug::DebugSideTable;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_engine::{IsolateInfo, NativeModuleCacheKey, NativeModuleInfo, WeakScriptHandle};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::list::list;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::shared_ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::pair;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_isolate;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_context::Context;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_function::Function;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_object::Object;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_script::{CachedData, Module, ScriptType};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::machine_type::MachineRepresentation;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::backend::instruction::{AllocatedOperand, ConstantOperand};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::roots::roots::RootIndex;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UEnumeration {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UHashtable {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UResourceBundle {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IOCodecvt {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IOMarker {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IOWideData {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dirstream {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SynchLocksHeld {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SynchWaitParams {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StorageTagCheckedCompare {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StorageTag<Ts0, Ts1> {
    _unknown: [u8; 0],
    pub _of: PhantomData<(Ts0, Ts1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnableBrpTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnableMemoryTaggingTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnableTighterAlignedAllocBoundTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EventuallyZeroFreedMemoryTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncompleteType {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Dummy {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongMemberTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntracedMemberTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMemberTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ByteSizeTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BMPSet {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollationKey {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTimeMatcher {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DistanceInfo {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Edits {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedString {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatParser {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedDateIntervalData {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedListData {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedRelativeDateTimeData {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hashtable {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LSR {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LikelySubtags {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListFormatInternal {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocaleDistance {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MeasureUnitImpl {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PatternMap {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelativeDateTimeCacheData {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuleChain {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedBreakIterator {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedNumberFormat {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedPluralRules {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StandardPluralRanges {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TZDBTimeZoneNames {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeZoneGenericNames {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UVector {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UVector32 {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeSetStringSpan {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleNumberFormatter {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AffixPatternProvider {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecNum {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecimalFormatFields {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecimalFormatWarehouse {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecimalQuantity {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberFormatterImpl {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberRangeFormatterImpl {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UFormattedNumberData {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UFormattedNumberRangeData {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PartitionDirectMapExtent {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PartitionSuperPageExtentEntry {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotSpanMetadata {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadCache {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_value_type<_Key, _Tp> {
    _unknown: [u8; 0],
    pub _of: PhantomData<(_Key, _Tp)>,
}

#[cfg(feature = "v8")]
pub type HashValueTypeNodeBase = __hash_value_type<Ptr<BasicBlock>, vector<Ptr<NodeBase>, allocator<Ptr<NodeBase>>>>;

#[cfg(feature = "v8")]
pub type HashValueTypeGeneratorSplitEdge =
    __hash_value_type<Ptr<BasicBlock>, vector<GeneratorSplitEdge, allocator<GeneratorSplitEdge>>>;

#[cfg(feature = "v8")]
pub type HashValueTypeDebugSideTable =
    __hash_value_type<Ptr<WasmCode>, unique_ptr<DebugSideTable, default_delete<DebugSideTable>>>;

#[cfg(feature = "v8")]
pub type HashValueTypePageMemoryRegion =
    __hash_value_type<Ptr<PageMemoryRegion>, unique_ptr<PageMemoryRegion, default_delete<PageMemoryRegion>>>;

#[cfg(feature = "v8")]
pub type HashValueTypeI32UnorderedMap =
    __hash_value_type<i32, unique_ptr<UnorderedMapInspectedContext, default_delete<UnorderedMapInspectedContext>>>;

#[cfg(feature = "v8")]
pub type HashValueTypeV8ConsoleMessageStorage =
    __hash_value_type<i32, unique_ptr<V8ConsoleMessageStorage, default_delete<V8ConsoleMessageStorage>>>;

pub type HashValueTypeI32VectorI32 = __hash_value_type<i32, vector<i32, allocator<i32>>>;

#[cfg(feature = "v8")]
pub type HashValueTypeSampler = __hash_value_type<i32, vector<Ptr<Sampler>, allocator<Ptr<Sampler>>>>;

#[cfg(feature = "unittests")]
pub type HashValueTypeCrashKeyStoreEntry =
    __hash_value_type<string, unique_ptr<CrashKeyStoreEntry, default_delete<CrashKeyStoreEntry>>>;

#[cfg(feature = "v8")]
pub type HashValueTypeFlag = __hash_value_type<string, vector<Ptr<Flag>, allocator<Ptr<Flag>>>>;

#[cfg(feature = "torque_base")]
pub type HashValueTypeDeclarable = __hash_value_type<string, vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>>;

pub type HashValueTypeU32 = __hash_value_type<u32, vector<u32, allocator<u32>>>;

pub type HashValueTypeUsizeU32 = __hash_value_type<u32, vector<usize, allocator<usize>>>;

pub type HashValueTypeI8 = __hash_value_type<usize, UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>>;

pub type HashValueTypeUsizeUsize = __hash_value_type<usize, vector<usize, allocator<usize>>>;

#[cfg(feature = "v8")]
pub type HashValueTypeHeapObject =
    __hash_value_type<Ptr<BasePage>, unique_ptr<UnorderedSetHeapObject, default_delete<UnorderedSetHeapObject>>>;

#[cfg(feature = "v8")]
pub type HashValueTypeIsolateInfo =
    __hash_value_type<Ptr<Isolate>, unique_ptr<IsolateInfo, default_delete<IsolateInfo>>>;

#[cfg(feature = "v8")]
pub type HashValueTypeTypedSlots =
    __hash_value_type<Ptr<MutablePage>, unique_ptr<TypedSlots, default_delete<TypedSlots>>>;

#[cfg(feature = "v8")]
pub type HashValueTypeSamplingHeapProfilerSample = __hash_value_type<
    Ptr<SamplingHeapProfilerSample>,
    unique_ptr<SamplingHeapProfilerSample, default_delete<SamplingHeapProfilerSample>>,
>;

#[cfg(feature = "v8")]
pub type HashValueTypeBytecodeSequenceNode =
    __hash_value_type<Bytecode, unique_ptr<BytecodeSequenceNode, default_delete<BytecodeSequenceNode>>>;

#[cfg(feature = "v8")]
pub type HashValueTypeAsyncCompileJob =
    __hash_value_type<Ptr<AsyncCompileJob>, unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>>>;

#[cfg(feature = "v8")]
pub type HashValueTypeNativeModuleInfo =
    __hash_value_type<Ptr<NativeModule>, unique_ptr<NativeModuleInfo, default_delete<NativeModuleInfo>>>;

#[cfg(feature = "v8")]
pub type HashValueTypeWeakScriptHandle =
    __hash_value_type<Ptr<NativeModule>, vector<WeakScriptHandle, allocator<WeakScriptHandle>>>;

#[cfg(feature = "v8")]
pub type HashValueTypeWasmCode = __hash_value_type<Ptr<NativeModule>, vector<Ptr<WasmCode>, allocator<Ptr<WasmCode>>>>;

#[cfg(feature = "v8")]
pub type HashValueTypeValue = __hash_value_type<String16, unique_ptr<Value, default_delete<Value>>>;

#[cfg(feature = "v8")]
pub type HashValueTypeI32VectorString16 = __hash_value_type<String16, vector<i32, allocator<i32>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __iterator_pair<A0> {
    _unknown: [u8; 0],
    pub _of: PhantomData<A0>,
}

#[cfg(feature = "v8")]
pub type IteratorPairBitset = __iterator_pair<__bit_iterator<__bitset<2, 128>, false>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __single_iterator<A0> {
    _unknown: [u8; 0],
    pub _of: PhantomData<A0>,
}

#[cfg(feature = "v8")]
pub type SingleIteratorBitset = __single_iterator<__bit_iterator<__bitset<2, 128>, false>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __thread_struct_imp {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __value_type<_Key, _Tp> {
    _unknown: [u8; 0],
    pub _of: PhantomData<(_Key, _Tp)>,
}

pub type ValueTypeTask = __value_type<f64, unique_ptr<Task, default_delete<Task>>>;

#[cfg(feature = "torque_base")]
pub type ValueTypeInstanceTypeTreeI32 =
    __value_type<i32, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>;

#[cfg(feature = "v8")]
pub type ValueTypeProtocolPromiseHandler =
    __value_type<isize, unique_ptr<ProtocolPromiseHandler, default_delete<ProtocolPromiseHandler>>>;

#[cfg(feature = "shell")]
pub type ValueTypeModuleString = __value_type<pair<string, ModuleType>, Global<Module>>;

#[cfg(feature = "shell")]
pub type ValueTypeObject = __value_type<pair<string, ModuleType>, Global<Object>>;

#[cfg(feature = "shell")]
pub type ValueTypeCachedData =
    __value_type<pair<string, ScriptType>, unique_ptr<CachedData, default_delete<CachedData>>>;

#[cfg(feature = "shell")]
pub type ValueTypeContext = __value_type<shared_ptr<Worker>, pair<Global<Context>, Global<Function>>>;

#[cfg(feature = "v8")]
pub type ValueTypeCalendar = __value_type<string, unique_ptr<calendar::Calendar, default_delete<calendar::Calendar>>>;

#[cfg(feature = "v8")]
pub type ValueTypeDateTimePatternGenerator =
    __value_type<string, unique_ptr<DateTimePatternGenerator, default_delete<DateTimePatternGenerator>>>;

#[cfg(feature = "v8")]
pub type ValueTypeSimpleDateFormat =
    __value_type<string, unique_ptr<SimpleDateFormat, default_delete<SimpleDateFormat>>>;

pub type ValueTypeSyncPointState = __value_type<string, unique_ptr<SyncPointState, default_delete<SyncPointState>>>;

#[cfg(feature = "unittests")]
pub type ValueTypeGcHistogram = __value_type<string, unique_ptr<GcHistogram, default_delete<GcHistogram>>>;

#[cfg(feature = "torque_base")]
pub type ValueTypeExternMacro = __value_type<string, vector<Ptr<ExternMacro>, allocator<Ptr<ExternMacro>>>>;

#[cfg(feature = "redline")]
pub type ValueTypeHit = __value_type<string, vector<Hit, allocator<Hit>>>;

#[cfg(feature = "v8")]
pub type ValueTypeI32 = __value_type<tuple<SlotKind, i32, Ptr<rt::c_void>>, i32>;

#[cfg(feature = "testing")]
pub type ValueTypeModuleU16 = __value_type<vector<u16, allocator<u16>>, Global<Module>>;

#[cfg(feature = "mksnapshot")]
pub type ValueTypeRootIndex = __value_type<u32, list<RootIndex, allocator<RootIndex>>>;

#[cfg(feature = "v8")]
pub type ValueTypeAllocationNode = __value_type<usize, unique_ptr<AllocationNode, default_delete<AllocationNode>>>;

#[cfg(feature = "v8")]
pub type ValueTypeWasmCode = __value_type<usize, unique_ptr<WasmCode, default_delete<WasmCode>>>;

pub type ValueTypeUsize = __value_type<usize, vector<usize, allocator<usize>>>;

#[cfg(feature = "shell")]
pub type ValueTypeFunction = __value_type<Ptr<v8_isolate::Isolate>, pair<Global<Function>, Global<Context>>>;

#[cfg(feature = "v8")]
pub type ValueTypeI32Vector = __value_type<Ptr<Label>, vector<i32, allocator<i32>>>;

#[cfg(feature = "unittests")]
pub type ValueTypeAllocatedOperand =
    __value_type<MachineRepresentation, vector<AllocatedOperand, allocator<AllocatedOperand>>>;

#[cfg(feature = "unittests")]
pub type ValueTypeConstantOperand =
    __value_type<MachineRepresentation, vector<ConstantOperand, allocator<ConstantOperand>>>;

#[cfg(feature = "v8")]
pub type ValueTypeNode = __value_type<Ptr<CodeAssemblerVariableImpl>, vector<Ptr<Node>, allocator<Ptr<Node>>>>;

#[cfg(feature = "v8")]
pub type ValueTypeOpIndex = __value_type<OpIndex, SmallMapMap<select_equal_key_equal_key<MapOpIndex>, OpIndex>>;

#[cfg(feature = "torque_base")]
pub type ValueTypeInstanceTypeTreeInstanceTypeTree =
    __value_type<Ptr<InstanceTypeTree>, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>;

#[cfg(feature = "torque_base")]
pub type ValueTypeDeclarable = __value_type<SourceId, vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>>;

#[cfg(feature = "v8")]
pub type ValueTypeNativeModule =
    __value_type<NativeModuleCacheKey, optional<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>>;

#[cfg(feature = "v8")]
pub type ValueTypeDisassemblyCollectorImpl =
    __value_type<String16, unique_ptr<DisassemblyCollectorImpl, default_delete<DisassemblyCollectorImpl>>>;

#[cfg(feature = "v8")]
pub type ValueTypeLocation = __value_type<String16, unique_ptr<Location, default_delete<Location>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Calendar {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Duration {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Instant {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParsedDate {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParsedDateTime {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParsedZonedDateTime {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainDate {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainDateTime {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainMonthDay {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainTime {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainYearMonth {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Provider {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZonedDateTime {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeepFlagTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptArgumentsTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowAllocationTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearFreedMemoryModeTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearRecordedSlotsTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeObjectRequiredTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateSourcePositionsTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomDeleterTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyDeleterTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCEpochTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasGuardRegionsTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectSizeTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HexAddressTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImmutableFlagTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InSharedSpaceTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InferNameTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializedFlagTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InvalidateExternalPointerSlotsTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InvalidateRecordedSlotsTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDispatchHandleAliasTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerformHeapLimitCheckTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerformIneffectiveMarkCompactCheckTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResizableFlagTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFlagTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Simulator {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeCache {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignmentCheckTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanThrowTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnforceBoundsCheckTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyDeoptOnThrowTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerIsolateCompilerCache {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Subgraph<BaseT> {
    _unknown: [u8; 0],
    pub _of: PhantomData<BaseT>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpdateTypeOnContradictionTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReportStatisticsModeTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyNamesTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValidationFlagTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_imp {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __spawn_action {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dir_stream {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkAsIndirectJumpTargetTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct locale_imp {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMessageData {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DestroySourceTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsKnownTaggedPointerTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingModeTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsNewGenerationTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpdateResultTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapAlloc {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerifyNoSlotsRecordedTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevReducerEagerDeoptFrameScope<BaseT> {
    _unknown: [u8; 0],
    pub _of: PhantomData<BaseT>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevReducerLazyDeoptFrameScope<BaseT> {
    _unknown: [u8; 0],
    pub _of: PhantomData<BaseT>,
}

#[cfg(feature = "libv8.so")]
#[path = "embed/opaque.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
