use crate::include::v8_platform::TaskRunner;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{shared_ptr, weak_ptr};
use crate::lib::__memory::unique_ptr::{unique_ptr_SyncPointState, unique_ptr_vector_i32};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{pair, pair_const_string_i32};
use crate::lib::__vector::vector::vector_u16;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::map::map_string_usize;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::SourceLocation;
use crate::src::base::platform::time::TimeTicks;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::Payload;
#[cfg(feature = "benchmarks")]
use crate::test_::benchmarks::cpp::bindings::WrapperTypeInfo;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::src::statistics::ComputeStats_CounterStat;
#[cfg(feature = "cctest")]
use crate::test_::cctest::cctest::CcTest;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolInfo;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::BindingInfo;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::program::Program;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::selection::SelectorRegistry_Entry;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generator::Generator;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::explore::Action;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::mutator::Mutator;
#[cfg(feature = "redline")]
use crate::lib::__vector::vector::vector_Hit;
#[cfg(feature = "shell")]
use crate::lib::__utility::pair::pair_Global_Context_Global_Function;
#[cfg(feature = "shell")]
use crate::src::d8::d8::{Counter, Worker};
#[cfg(feature = "shell")]
use crate::src::d8::d8_platforms::DelayedTasksPlatform_DelayedTaskRunner;
#[cfg(feature = "testing")]
use crate::test_::inspector::devtools_session::DevToolsSession;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSuite;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo;
#[cfg(feature = "torque_base")]
use crate::lib::__vector::vector::{vector_Declarable_ptr, vector_const_ExternMacro_ptr};
#[cfg(feature = "torque_base")]
use crate::lib::map::{JsonObject, map_string_SourcePosition};
#[cfg(feature = "torque_base")]
use crate::src::torque::ast::{AnnotationParameter, BitFieldStructDeclaration};
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::ExternMacro;
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::Symbol;
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::{Binding, LocalLabel, LocalValue};
#[cfg(feature = "torque_base")]
use crate::src::torque::instructions::DefinitionLocation;
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::json::JsonValue;
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::message::{PublishDiagnosticsParams, Request};
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::{SourceId, SourcePosition};
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{AggregateType, ClassType, VisitResult};
#[cfg(feature = "unittests")]
use crate::experimental::fuzztests::modules_fuzztest::ModuleGraphTest_ExportSnapshot;
#[cfg(feature = "unittests")]
use crate::lib::__memory::unique_ptr::{unique_ptr_Entry, unique_ptr_GcHistogram};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::smallmap_unittest::MoveOnlyType;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::reducer_test::TestInstance_CapturedOperation;
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::swiss_name_dictionary_infra::CachedKey;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::run_wasm_simd_unittest::ShuffleKey;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::onepass::InstCond;
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
#[cfg(feature = "v8")]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(feature = "v8")]
use crate::include::v8_context::Context;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::include::v8_script::Module;
#[cfg(feature = "v8")]
use crate::include::v8_template::ObjectTemplate;
#[cfg(feature = "v8")]
use crate::include::v8_value::Value;
#[cfg(feature = "v8")]
use crate::lib::__bit_reference::__bit_iterator;
#[cfg(feature = "v8")]
use crate::lib::__memory::unique_ptr::{
    unique_ptr_Calendar, unique_ptr_DateTimePatternGenerator, unique_ptr_SimpleDateFormat,
};
#[cfg(feature = "v8")]
use crate::lib::__vector::vector::vector_Flag_ptr;
#[cfg(feature = "v8")]
use crate::lib::__vector::vector_bool::vector_bool;
#[cfg(feature = "v8")]
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::arg::FormatArgImpl;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
#[cfg(feature = "v8")]
use crate::src::ast::ast_value_factory::AstRawString;
#[cfg(feature = "v8")]
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
#[cfg(feature = "v8")]
use crate::src::base::small_vector::base_SmallVector_fb147;
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::base::unique_array::UniqueArray;
#[cfg(feature = "v8")]
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
#[cfg(feature = "v8")]
use crate::src::builtins::profile_data_reader::ProfileDataFromFileInternal;
#[cfg(feature = "v8")]
use crate::src::codegen::signature::Signature;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{InstructionOperand, ParallelMove, RpoNumber};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::jump_threading::GapJumpRecord_Record;
#[cfg(feature = "v8")]
use crate::src::compiler::branch_elimination::BranchCondition;
#[cfg(feature = "v8")]
use crate::src::compiler::csa_load_elimination::CsaLoadElimination_FieldInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::MapRef;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::persistent_map::compiler_PersistentMap_7e2e3;
#[cfg(feature = "v8")]
use crate::src::compiler::schedule::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    NoKeyData, SnapshotTableKey, turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_revec_reducer::{PackNode, ShufflePackNode};
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_gc_operator_reducer::NodeWithType;
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_load_elimination::WasmLoadElimination_FieldOrElementValue;
#[cfg(feature = "v8")]
use crate::src::diagnostics::compilation_statistics::{
    CompilationStatistics_OrderedStats, CompilationStatistics_PhaseStats,
};
#[cfg(feature = "v8")]
use crate::src::handles::handles::Handle;
#[cfg(feature = "v8")]
use crate::src::heap::object_stats::FieldStatsCollector_JSObjectFieldStats;
#[cfg(feature = "v8")]
use crate::src::inspector::injected_script::InjectedScript;
#[cfg(feature = "v8")]
use crate::src::inspector::inspected_context::InspectedContext;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger::V8Debugger_CachedStackFrameKey;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_barrier::V8DebuggerBarrier;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, StackFrame};
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{InlinedAllocation, ValueNode};
#[cfg(feature = "v8")]
use crate::src::objects::backing_store::BackingStore;
#[cfg(feature = "v8")]
use crate::src::objects::hash_table::EphemeronHashTable;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::instance_type::InstanceType;
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::objects::Object;
#[cfg(feature = "v8")]
use crate::src::objects::scope_info::ScopeInfo;
#[cfg(feature = "v8")]
use crate::src::objects::script::Script;
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::UnorderedStringSet;
#[cfg(feature = "v8")]
use crate::src::objects::string::String_;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
#[cfg(feature = "v8")]
use crate::src::parsing::scanner::Scanner_Location;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::{Capture, CharacterRange, Tree};
#[cfg(feature = "v8")]
use crate::src::wasm::inlining_tree::InliningTree;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{CanonicalTypeIndex, ModuleTypeIndex, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_import_wrapper_cache::ImportWrapperCacheKey;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::{AdaptiveMap, WireBytesRef};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_stack_wrapper_cache::StackEntryWrapperCacheKey;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
#[cfg(feature = "v8")]
use crate::src::zone::zone_compact_set::ZoneCompactSet;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::{SmallZoneVector, ZoneVector, internal_ZoneMap_b5bd3};
#[cfg(feature = "v8")]
use crate::src::zone::zone_list::ZoneList;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_i32_Hash_i32_e113;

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
pub struct _IO_codecvt {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _IO_marker {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _IO_wide_data {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dirstream {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __spawn_action {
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
pub struct StorageTag_checked_compare_88bc {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StorageTag<Ts0, Ts1> {
    _unknown: [u8; 0],
    pub _of: std::marker::PhantomData<(Ts0, Ts1)>,
}

pub type StorageTag_85cc = StorageTag<allocator<SourceLocation>, *mut SourceLocation>;

pub type StorageTag_allocator_SourceLocation_usize = StorageTag<allocator<SourceLocation>, usize>;

pub type StorageTag_allocator_Payload_Payload_ptr = StorageTag<allocator<Payload>, *mut Payload>;

pub type StorageTag_allocator_Payload_usize = StorageTag<allocator<Payload>, usize>;

#[cfg(feature = "v8")]
pub type StorageTag_allocator_FormatArgImpl_usize = StorageTag<allocator<FormatArgImpl>, usize>;

pub type StorageTag_allocator_u8_u8_ptr = StorageTag<allocator<u8>, *mut u8>;

pub type StorageTag_allocator_u8_usize = StorageTag<allocator<u8>, usize>;

pub type StorageTag_usize_allocator_i32 = StorageTag<usize, allocator<i32>>;

#[cfg(feature = "unittests")]
pub type StorageTag_usize_allocator_InstCond = StorageTag<usize, allocator<InstCond>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogMessage_LogMessageData {
    _unknown: [u8; 0],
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
pub struct Locale_Heap_Alloc {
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
    pub _of: std::marker::PhantomData<(_Key, _Tp)>,
}

#[cfg(feature = "v8")]
pub type __hash_value_type_a458 = __hash_value_type<*const WasmCode, UniqueArray<u8>>;

#[cfg(feature = "v8")]
pub type __hash_value_type_const_void_ptr_38e5 = __hash_value_type<*const rt::c_void, weak_ptr<BackingStore>>;

#[cfg(feature = "v8")]
pub type __hash_value_type_i32_shared_ptr_WasmWrapperHandle = __hash_value_type<i32, shared_ptr<WasmWrapperHandle>>;

#[cfg(feature = "v8")]
pub type __hash_value_type_i32_shared_ptr_InjectedScript = __hash_value_type<i32, shared_ptr<InjectedScript>>;

#[cfg(feature = "v8")]
pub type __hash_value_type_i32_shared_ptr_InspectedContext = __hash_value_type<i32, shared_ptr<InspectedContext>>;

#[cfg(feature = "v8")]
pub type __hash_value_type_i32_weak_ptr_AsyncStackTrace = __hash_value_type<i32, weak_ptr<AsyncStackTrace>>;

#[cfg(feature = "v8")]
pub type __hash_value_type_i32_weak_ptr_V8DebuggerBarrier = __hash_value_type<i32, weak_ptr<V8DebuggerBarrier>>;

#[cfg(feature = "v8")]
pub type __hash_value_type_i32_Global_Value = __hash_value_type<i32, Global<Value>>;

#[cfg(feature = "v8")]
pub type __hash_value_type_i32_948b =
    __hash_value_type<i32, DoublyThreadedList<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, OffsetListTraits>>;

#[cfg(feature = "v8")]
pub type __hash_value_type_i32_SmallVector_i32_32 = __hash_value_type<i32, base_SmallVector_fb147<i32, 32>>;

#[cfg(feature = "v8")]
pub type __hash_value_type_i32_Handle_Object = __hash_value_type<i32, Handle<Object>>;

#[cfg(feature = "v8")]
pub type __hash_value_type_i32_Handle_ScopeInfo = __hash_value_type<i32, Handle<ScopeInfo>>;

#[cfg(feature = "v8")]
pub type __hash_value_type_i32_Tagged_ScopeInfo = __hash_value_type<i32, internal_Tagged_c3d49<ScopeInfo>>;

#[cfg(feature = "v8")]
pub type __hash_value_type_i32_f312 = __hash_value_type<i32, SnapshotTableKey<*const ValueNode, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __hash_value_type_pair_i32_i8_Node_ptr = __hash_value_type<pair<i32, i8>, *mut Node>;

pub type __hash_value_type_pair_i32_i32_i32 = __hash_value_type<pair<i32, i32>, i32>;

#[cfg(feature = "v8")]
pub type __hash_value_type_pair_isize_i8_Node_ptr = __hash_value_type<pair<isize, i8>, *mut Node>;

#[cfg(feature = "cctest")]
pub type __hash_value_type_string_CcTest_ptr = __hash_value_type<basic_string<i8>, *mut CcTest>;

pub type __hash_value_type_string_bool = __hash_value_type<basic_string<i8>, bool>;

pub type __hash_value_type_string_f64 = __hash_value_type<basic_string<i8>, f64>;

pub type __hash_value_type_string_i32 = __hash_value_type<basic_string<i8>, i32>;

#[cfg(feature = "redline")]
pub type __hash_value_type_string_Action = __hash_value_type<basic_string<i8>, Action>;

#[cfg(feature = "torque_base")]
pub type __hash_value_type_string_9645 =
    __hash_value_type<basic_string<i8>, __Cr_optional_15d95<*mut Binding<LocalLabel>>>;

#[cfg(feature = "torque_base")]
pub type __hash_value_type_string_0be9 =
    __hash_value_type<basic_string<i8>, __Cr_optional_15d95<*mut Binding<LocalValue>>>;

pub type __hash_value_type_string_string = __hash_value_type<basic_string<i8>, basic_string<i8>>;

#[cfg(feature = "unittests")]
pub type __hash_value_type_string_unique_ptr_Entry = __hash_value_type<basic_string<i8>, unique_ptr_Entry>;

#[cfg(feature = "v8")]
pub type __hash_value_type_string_vector_Flag_ptr = __hash_value_type<basic_string<i8>, vector_Flag_ptr>;

#[cfg(feature = "torque_base")]
pub type __hash_value_type_string_vector_Declarable_ptr = __hash_value_type<basic_string<i8>, vector_Declarable_ptr>;

#[cfg(feature = "testing")]
pub type __hash_value_type_string_TestSuite_ptr = __hash_value_type<basic_string<i8>, *mut TestSuite>;

pub type __hash_value_type_string_usize = __hash_value_type<basic_string<i8>, usize>;

#[cfg(feature = "shell")]
pub type __hash_value_type_string_Counter_ptr = __hash_value_type<basic_string<i8>, *mut Counter>;

#[cfg(feature = "builtins")]
pub type __hash_value_type_string_67a5 = __hash_value_type<basic_string<i8>, ProfileDataFromFileInternal>;

#[cfg(feature = "v8")]
pub type __hash_value_type_string_InstanceType = __hash_value_type<basic_string<i8>, InstanceType>;

#[cfg(feature = "unittests")]
pub type __hash_value_type_string_CachedKey = __hash_value_type<basic_string<i8>, CachedKey>;

#[cfg(feature = "redline")]
pub type __hash_value_type_string_view_BindingInfo =
    __hash_value_type<basic_string_view<i8, char_traits_i8>, BindingInfo>;

#[cfg(feature = "v8")]
pub type __hash_value_type_u32_ZoneList_CharacterRange_ptr = __hash_value_type<u32, *mut ZoneList<CharacterRange>>;

pub type __hash_value_type_usize_string = __hash_value_type<usize, basic_string<i8>>;

#[cfg(feature = "v8")]
pub type __hash_value_type_usize_weak_ptr_AsyncStackTrace = __hash_value_type<usize, weak_ptr<AsyncStackTrace>>;

#[cfg(feature = "v8")]
pub type __hash_value_type_usize_Global_Context = __hash_value_type<usize, Global<Context>>;

#[cfg(feature = "shell")]
pub type __hash_value_type_Global_Module_string = __hash_value_type<Global<Module>, basic_string<i8>>;

#[cfg(feature = "shell")]
pub type __hash_value_type_TaskRunner_ptr_c9b3 =
    __hash_value_type<*mut TaskRunner, weak_ptr<DelayedTasksPlatform_DelayedTaskRunner>>;

#[cfg(feature = "v8")]
pub type __hash_value_type_JSDispatchHandle_u32 = __hash_value_type<StrongAlias<JSDispatchHandleAliasTag, u32>, u32>;

#[cfg(feature = "v8")]
pub type __hash_value_type_Handle_HeapObject_usize = __hash_value_type<Handle<HeapObject>, usize>;

#[cfg(feature = "v8")]
pub type __hash_value_type_Handle_Module_a137 =
    __hash_value_type<Handle<crate::src::objects::module::Module>, *mut UnorderedStringSet>;

#[cfg(feature = "v8")]
pub type __hash_value_type_Handle_String__Handle_Object = __hash_value_type<Handle<String_>, Handle<Object>>;

#[cfg(feature = "v8")]
pub type __hash_value_type_FunctionSig_ModuleTypeIndex = __hash_value_type<Signature<ValueType>, ModuleTypeIndex>;

#[cfg(feature = "v8")]
pub type __hash_value_type_c768 =
    __hash_value_type<internal_Tagged_c3d49<EphemeronHashTable>, flat_hash_set_i32_Hash_i32_e113>;

#[cfg(feature = "v8")]
pub type __hash_value_type_Tagged_HeapObject_Tagged_Map =
    __hash_value_type<Tagged_HeapObject, internal_Tagged_c3d49<Map>>;

#[cfg(feature = "v8")]
pub type __hash_value_type_Tagged_Map_JSObjectFieldStats =
    __hash_value_type<internal_Tagged_c3d49<Map>, FieldStatsCollector_JSObjectFieldStats>;

#[cfg(feature = "v8")]
pub type __hash_value_type_Node_ptr_ZoneVector_Node_ptr = __hash_value_type<*mut Node, ZoneVector<*mut Node>>;

#[cfg(feature = "v8")]
pub type __hash_value_type_RpoNumber_ZoneVector_Record = __hash_value_type<RpoNumber, ZoneVector<GapJumpRecord_Record>>;

#[cfg(feature = "v8")]
pub type __hash_value_type_OpIndex_ZoneVector_PackNode_ptr = __hash_value_type<OpIndex, ZoneVector<*mut PackNode>>;

#[cfg(feature = "v8")]
pub type __hash_value_type_OpIndex_6812 = __hash_value_type<OpIndex, ZoneVector<*mut ShufflePackNode>>;

#[cfg(feature = "v8")]
pub type __hash_value_type_9ecf = __hash_value_type<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>;

#[cfg(feature = "v8")]
pub type __hash_value_type_eca0 = __hash_value_type<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>;

#[cfg(feature = "v8")]
pub type __hash_value_type_String16_716b = __hash_value_type<String16, shared_ptr<V8DebuggerScript>>;

#[cfg(feature = "v8")]
pub type __hash_value_type_ebdf = __hash_value_type<V8Debugger_CachedStackFrameKey, weak_ptr<StackFrame>>;

#[cfg(feature = "v8")]
pub type __hash_value_type_void_ptr_106d = __hash_value_type<*mut rt::c_void, weak_ptr<AsyncStackTrace>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __iterator_pair<A0> {
    _unknown: [u8; 0],
    pub _of: std::marker::PhantomData<A0>,
}

#[cfg(feature = "unittests")]
pub type __iterator_pair_24da = __iterator_pair<__bit_iterator<vector_bool, true>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __single_iterator<A0> {
    _unknown: [u8; 0],
    pub _of: std::marker::PhantomData<A0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __thread_struct_imp {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __value_type<_Key, _Tp> {
    _unknown: [u8; 0],
    pub _of: std::marker::PhantomData<(_Key, _Tp)>,
}

#[cfg(feature = "benchmarks")]
pub type __value_type_d5ee = __value_type<*mut WrapperTypeInfo, Global<ObjectTemplate>>;

#[cfg(feature = "torque_base")]
pub type __value_type_fn_Symbol = __value_type<Option<unsafe fn(*mut *const i8) -> bool>, Symbol>;

pub type __value_type_const_string_const_string = __value_type<basic_string<i8>, basic_string<i8>>;

#[cfg(feature = "v8")]
pub type __value_type_const_string_MeasureUnit = __value_type<basic_string<i8>, MeasureUnit>;

#[cfg(feature = "v8")]
pub type __value_type_9c3c = __value_type<*const AstRawString, pair<*const AstRawString, Scanner_Location>>;

#[cfg(feature = "torque_base")]
pub type __value_type_const_ExternMacro_ptr_string = __value_type<*const ExternMacro, basic_string<i8>>;

#[cfg(feature = "testing")]
pub type __value_type_i32_fd3b = __value_type<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>>;

pub type __value_type_i32_string = __value_type<i32, basic_string<i8>>;

#[cfg(feature = "unittests")]
pub type __value_type_i32_MoveOnlyType_i32 = __value_type<i32, MoveOnlyType<i32>>;

#[cfg(feature = "v8")]
pub type __value_type_i32_Handle_Script = __value_type<i32, Handle<Script>>;

#[cfg(feature = "v8")]
pub type __value_type_i32_47e8 = __value_type<i32, *mut internal_ZoneMap_b5bd3<i32, *mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type __value_type_i32_216e =
    __value_type<i32, compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>>;

#[cfg(feature = "v8")]
pub type __value_type_pair_i32_String16_f64 = __value_type<pair<i32, String16>, f64>;

#[cfg(feature = "v8")]
pub type __value_type_pair_i32_String16_i32 = __value_type<pair<i32, String16>, i32>;

pub type __value_type_pair_isize_isize_i32 = __value_type<pair<isize, isize>, i32>;

#[cfg(feature = "shell")]
pub type __value_type_73d7 = __value_type<pair_const_string_i32, Global<Module>>;

#[cfg(feature = "shell")]
pub type __value_type_0e08 = __value_type<pair_const_string_i32, Global<crate::include::v8_object::Object>>;

pub type __value_type_pair_usize_usize_bool = __value_type<pair<usize, usize>, bool>;

pub type __value_type_pair_usize_usize_u32 = __value_type<pair<usize, usize>, u32>;

#[cfg(feature = "v8")]
pub type __value_type_a3a9 = __value_type<pair<*mut Node, usize>, BranchCondition>;

#[cfg(feature = "v8")]
pub type __value_type_pair_Node_ptr_usize_NodeWithType = __value_type<pair<*mut Node, usize>, NodeWithType>;

#[cfg(feature = "v8")]
pub type __value_type_5775 = __value_type<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand>;

#[cfg(feature = "shell")]
pub type __value_type_1711 = __value_type<shared_ptr<Worker>, pair_Global_Context_Global_Function>;

#[cfg(feature = "cctest")]
pub type __value_type_string_CcTest_ptr = __value_type<basic_string<i8>, *mut CcTest>;

#[cfg(feature = "benchmarks")]
pub type __value_type_string_CounterStat = __value_type<basic_string<i8>, ComputeStats_CounterStat>;

#[cfg(feature = "unittests")]
pub type __value_type_string_Value = __value_type<basic_string<i8>, crate::lib::json::value::Value>;

#[cfg(feature = "benchmarks")]
pub type __value_type_string_Counter = __value_type<
    basic_string<i8>,
    crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter,
>;

#[cfg(feature = "torque_base")]
pub type __value_type_string_const_JsonObject_ptr = __value_type<basic_string<i8>, *const JsonObject>;

#[cfg(feature = "torque_base")]
pub type __value_type_string_const_AggregateType_ptr = __value_type<basic_string<i8>, *const AggregateType>;

#[cfg(feature = "torque_base")]
pub type __value_type_string_const_ClassType_ptr = __value_type<basic_string<i8>, *const ClassType>;

pub type __value_type_string_i32 = __value_type<basic_string<i8>, i32>;

#[cfg(feature = "redline")]
pub type __Cr___value_type_string_Entry_b9584 = __value_type<basic_string<i8>, SelectorRegistry_Entry<Program>>;

#[cfg(feature = "redline")]
pub type __Cr___value_type_string_Entry_94c25 = __value_type<basic_string<i8>, SelectorRegistry_Entry<Generator>>;

#[cfg(feature = "redline")]
pub type __Cr___value_type_string_Entry_88e92 = __value_type<basic_string<i8>, SelectorRegistry_Entry<Mutator>>;

pub type __value_type_string_map_string_usize = __value_type<basic_string<i8>, map_string_usize>;

#[cfg(feature = "torque_base")]
pub type __value_type_string_map_string_SourcePosition = __value_type<basic_string<i8>, map_string_SourcePosition>;

pub type __value_type_string_pair_usize_usize = __value_type<basic_string<i8>, pair<usize, usize>>;

#[cfg(feature = "torque_base")]
pub type __value_type_string_5731 = __value_type<basic_string<i8>, pair<AnnotationParameter, SourcePosition>>;

#[cfg(feature = "v8")]
pub type __value_type_string_unique_ptr_Calendar = __value_type<basic_string<i8>, unique_ptr_Calendar>;

#[cfg(feature = "v8")]
pub type __value_type_string_43e6 = __value_type<basic_string<i8>, unique_ptr_DateTimePatternGenerator>;

#[cfg(feature = "v8")]
pub type __value_type_string_800c = __value_type<basic_string<i8>, unique_ptr_SimpleDateFormat>;

pub type __value_type_string_unique_ptr_vector_i32 = __value_type<basic_string<i8>, unique_ptr_vector_i32>;

pub type __value_type_string_unique_ptr_SyncPointState = __value_type<basic_string<i8>, unique_ptr_SyncPointState>;

#[cfg(feature = "unittests")]
pub type __value_type_string_unique_ptr_GcHistogram = __value_type<basic_string<i8>, unique_ptr_GcHistogram>;

#[cfg(feature = "torque_base")]
pub type __value_type_string_3e33 = __value_type<basic_string<i8>, vector_const_ExternMacro_ptr>;

#[cfg(feature = "redline")]
pub type __value_type_string_vector_Hit = __value_type<basic_string<i8>, vector_Hit>;

#[cfg(feature = "testing")]
pub type __value_type_string_2407 =
    __value_type<basic_string<i8>, TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo>;

pub type __value_type_string_usize = __value_type<basic_string<i8>, usize>;

#[cfg(feature = "unittests")]
pub type __value_type_string_ExportSnapshot = __value_type<basic_string<i8>, ModuleGraphTest_ExportSnapshot>;

#[cfg(feature = "unittests")]
pub type __value_type_string_Global_Module = __value_type<basic_string<i8>, Global<Module>>;

pub type __value_type_string_TimeTicks = __value_type<basic_string<i8>, TimeTicks>;

#[cfg(feature = "v8")]
pub type __value_type_string_OrderedStats = __value_type<basic_string<i8>, CompilationStatistics_OrderedStats>;

#[cfg(feature = "v8")]
pub type __value_type_string_PhaseStats = __value_type<basic_string<i8>, CompilationStatistics_PhaseStats>;

#[cfg(feature = "cctest")]
pub type __value_type_string_SymbolInfo = __value_type<basic_string<i8>, RegexParser_SymbolInfo>;

#[cfg(feature = "unittests")]
pub type __value_type_string_CapturedOperation = __value_type<basic_string<i8>, TestInstance_CapturedOperation>;

#[cfg(feature = "torque_base")]
pub type __value_type_string_2034 = __value_type<basic_string<i8>, *mut BitFieldStructDeclaration>;

#[cfg(feature = "torque_base")]
pub type __value_type_string_LocalValue = __value_type<basic_string<i8>, LocalValue>;

#[cfg(feature = "torque_base")]
pub type __value_type_string_SourceId = __value_type<basic_string<i8>, SourceId>;

#[cfg(feature = "torque_base")]
pub type __value_type_string_SourcePosition = __value_type<basic_string<i8>, SourcePosition>;

#[cfg(feature = "torque_base")]
pub type __value_type_string_Symbol = __value_type<basic_string<i8>, Symbol>;

#[cfg(feature = "torque_base")]
pub type __value_type_string_VisitResult = __value_type<basic_string<i8>, VisitResult>;

#[cfg(feature = "torque_base")]
pub type __value_type_string_JsonValue = __value_type<basic_string<i8>, JsonValue>;

#[cfg(feature = "unittests")]
pub type __value_type_string_CanonicalTypeIndex = __value_type<basic_string<i8>, CanonicalTypeIndex>;

pub type __value_type_string_view_i32 = __value_type<basic_string_view<i8, char_traits_i8>, i32>;

#[cfg(feature = "testing")]
pub type __value_type_vector_u16_Global_Module = __value_type<vector_u16, Global<Module>>;

pub type __value_type_u32_string = __value_type<u32, basic_string<i8>>;

#[cfg(feature = "v8")]
pub type __value_type_u32_Vector_InliningTree_ptr = __value_type<u32, base_Vector_02473<*mut InliningTree>>;

#[cfg(feature = "v8")]
pub type __value_type_u32_f1ab =
    __value_type<u32, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>>;

#[cfg(feature = "v8")]
pub type __value_type_u32_NameMap = __value_type<u32, AdaptiveMap<WireBytesRef>>;

#[cfg(feature = "v8")]
pub type __value_type_usize_f017 = __value_type<usize, pair<usize, *mut NativeModule>>;

#[cfg(feature = "unittests")]
pub type __value_type_usize_MoveOnlyType_usize = __value_type<usize, MoveOnlyType<usize>>;

#[cfg(feature = "v8")]
pub type __value_type_Isolate_ptr_b0c6 = __value_type<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>;

#[cfg(feature = "v8")]
pub type __value_type_Vector_const_u32_Tree_ptr = __value_type<base_Vector_d161b<u32>, *mut Tree>;

#[cfg(feature = "v8")]
pub type __value_type_MapRef_ZoneVector_MapRef = __value_type<MapRef, ZoneVector<MapRef>>;

#[cfg(feature = "v8")]
pub type __value_type_Node_ptr_ZoneCompactSet_MapRef = __value_type<*mut Node, ZoneCompactSet<MapRef>>;

#[cfg(feature = "v8")]
pub type __value_type_Node_ptr_ZoneVector_Node_ptr = __value_type<*mut Node, ZoneVector<*mut Node>>;

#[cfg(feature = "v8")]
pub type __value_type_Node_ptr_1ca8 =
    __value_type<*mut Node, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>>;

#[cfg(feature = "v8")]
pub type __value_type_Node_ptr_ebf7 =
    __value_type<*mut Node, compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>>;

#[cfg(feature = "v8")]
pub type __value_type_bf72 = __value_type<*mut InlinedAllocation, SmallZoneVector<*mut InlinedAllocation, 2>>;

#[cfg(feature = "v8")]
pub type __value_type_Capture_ptr_ZoneList_i32_ptr = __value_type<*mut Capture, *mut ZoneList<i32>>;

#[cfg(feature = "torque_base")]
pub type __value_type_DefinitionLocation_string = __value_type<DefinitionLocation, basic_string<i8>>;

#[cfg(feature = "torque_base")]
pub type __value_type_SourceId_e699 = __value_type<SourceId, Request<PublishDiagnosticsParams>>;

#[cfg(feature = "unittests")]
pub type __value_type_ShuffleKey_const_array_i8_16 = __value_type<ShuffleKey, __Cr_array_b7f31<i8, 16>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dir_stream {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct recursive_directory_iterator___shared_imp {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct locale___imp {
    _unknown: [u8; 0],
}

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
pub struct DestroySourceTag {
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
pub struct IsKnownTaggedPointerTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsNewGenerationTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDispatchHandleAliasTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingModeTag {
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
pub struct VerifyNoSlotsRecordedTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkAsIndirectJumpTargetTag {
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
pub struct MaglevReducer_EagerDeoptFrameScope<BaseT> {
    _unknown: [u8; 0],
    pub _of: std::marker::PhantomData<BaseT>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevReducer_LazyDeoptFrameScope<BaseT> {
    _unknown: [u8; 0],
    pub _of: std::marker::PhantomData<BaseT>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Subgraph<BaseT> {
    _unknown: [u8; 0],
    pub _of: std::marker::PhantomData<BaseT>,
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
pub struct UpdateResultTag {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValidationFlagTag {
    _unknown: [u8; 0],
}
