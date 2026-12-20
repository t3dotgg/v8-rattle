use crate::experimental::fuzztests::modules_fuzztest::ExportSnapshot;
use crate::experimental::redline::core_::builder::BindingInfo;
use crate::include::v8_platform::TaskRunner;
use crate::lib::absl::types::source_location::SourceLocation;
use crate::lib::array::array;
use crate::lib::bit_reference::__bit_iterator;
use crate::lib::map::MapUsizeString;
use crate::lib::memory::{UniquePtrI32Vector, UniquePtrSyncPointState, allocator, shared_ptr, weak_ptr};
use crate::lib::optional::optional;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::tuple_2;
use crate::lib::utility::pair;
use crate::lib::vector::VectorU16Allocator;
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::unique_array::UniqueArray;
use crate::src::builtins::profile_data_reader::ProfileDataFromFileInternal;
use crate::src::codegen::signature::Signature;
use crate::src::handles::handles::Handle;
use crate::src::torque::instructions::DefinitionLocation;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetI32Allocator;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::Payload;
#[cfg(feature = "benchmarks")]
use crate::test_::benchmarks::cpp::bindings::WrapperTypeInfo;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::src::statistics::CounterStat;
#[cfg(feature = "cctest")]
use crate::test_::cctest::cctest::CcTest;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_disasm_regex_helper::SymbolInfo;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::program::Program;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::selection::SelectorRegistryEntry;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generator::Generator;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::mutator::Mutator;
#[cfg(feature = "redline")]
use crate::lib::vector::VectorHit;
#[cfg(feature = "shell")]
use crate::lib::utility::{PairContextGlobalFunction, PairStringBasicStringModuleType};
#[cfg(feature = "shell")]
use crate::src::d8::d8::Worker;
#[cfg(feature = "shell")]
use crate::src::d8::d8_platforms::DelayedTaskRunner;
#[cfg(feature = "testing")]
use crate::test_::inspector::devtools_session::DevToolsSession;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSuite;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::TypeParameterizedTestSuiteInfo;
#[cfg(feature = "torque_base")]
use crate::lib::map::{MapJsonValue, MapSourcePosition};
#[cfg(feature = "torque_base")]
use crate::lib::vector::{VectorDeclarablePtrAllocator, VectorExternMacro};
#[cfg(feature = "torque_base")]
use crate::src::torque::ast::{AnnotationParameter, BitFieldStructDeclaration};
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::ExternMacro;
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::Symbol;
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::{Binding, LocalLabel, LocalValue};
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::json::JsonValue;
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::message::{PublishDiagnosticsParams, RequestVtable};
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::{SourceId, SourcePosition};
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{AggregateType, ClassType, VisitResult};
#[cfg(feature = "unittests")]
use crate::lib::json::value;
#[cfg(feature = "unittests")]
use crate::lib::memory::{UniquePtrCrashKeyStoreEntry, UniquePtrGcHistogram};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::smallmap_unittest::MoveOnlyType;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::reducer_test::CapturedOperation;
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::swiss_name_dictionary_infra::CachedKey;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::run_wasm_simd_unittest::ShuffleKey;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::onepass::InstCond;
#[cfg(feature = "v8")]
use crate::experimental::redline::mutators::explore::Action;
#[cfg(feature = "v8")]
use crate::include::v8_object;
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
#[cfg(feature = "v8")]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(feature = "v8")]
use crate::include::v8_callbacks::CrashKeyId;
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
use crate::lib::absl::strings::internal::str_format::arg::FormatArgImpl;
#[cfg(feature = "v8")]
use crate::lib::memory::{UniquePtrCalendar, UniquePtrDateTimePatternGenerator, UniquePtrSimpleDateFormat};
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
#[cfg(feature = "v8")]
use crate::lib::vector::VectorFlagPtrAllocator;
#[cfg(feature = "v8")]
use crate::src::ast::ast_value_factory::AstRawString;
#[cfg(feature = "v8")]
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::base::vector::{ConstVector, Vector};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{InstructionOperand, ParallelMove, RpoNumber};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::jump_threading::GapJumpRecordRecord;
#[cfg(feature = "v8")]
use crate::src::compiler::branch_elimination::BranchCondition;
#[cfg(feature = "v8")]
use crate::src::compiler::csa_load_elimination::CsaLoadEliminationFieldInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::MapRef;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::persistent_map::PersistentMap;
#[cfg(feature = "v8")]
use crate::src::compiler::schedule::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{NoKeyData, SnapshotTableKey, SnapshotTableKeyKeyDataOpIndex_2};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_revec_reducer::{PackNode, ShufflePackNode};
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_gc_operator_reducer::NodeWithType;
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_load_elimination::FieldOrElementValue;
#[cfg(feature = "v8")]
use crate::src::copies::lib::vector::VectorBoolAllocator;
#[cfg(feature = "v8")]
use crate::src::d8::d8::Counter;
#[cfg(feature = "v8")]
use crate::src::diagnostics::compilation_statistics::{OrderedStats, PhaseStats};
#[cfg(feature = "v8")]
use crate::src::heap::object_stats::JSObjectFieldStats;
#[cfg(feature = "v8")]
use crate::src::inspector::injected_script::InjectedScript;
#[cfg(feature = "v8")]
use crate::src::inspector::inspected_context::InspectedContext;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger::CachedStackFrameKey;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_barrier::V8DebuggerBarrier;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, StackFrame};
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{InlinedAllocation, ValueNode};
#[cfg(feature = "v8")]
use crate::src::objects::module;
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
use crate::src::objects::string::String;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
#[cfg(feature = "v8")]
use crate::src::parsing::scanner::ScannerLocation;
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
use crate::src::zone::zone_containers::{SmallZoneVector, ZoneMap, ZoneVector};
#[cfg(feature = "v8")]
use crate::src::zone::zone_list::ZoneList;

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
pub struct StorageTagU32 {
    _unknown: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StorageTag<Ts0, Ts1> {
    _unknown: [u8; 0],
    pub _of: std::marker::PhantomData<(Ts0, Ts1)>,
}

pub type StorageTagSourceLocation = StorageTag<allocator<SourceLocation>, *mut SourceLocation>;

pub type StorageTagUsizeSourceLocation = StorageTag<allocator<SourceLocation>, usize>;

pub type StorageTagPayload = StorageTag<allocator<Payload>, *mut Payload>;

pub type StorageTagUsizePayload = StorageTag<allocator<Payload>, usize>;

#[cfg(feature = "v8")]
pub type StorageTagUsizeFormatArgImpl = StorageTag<allocator<FormatArgImpl>, usize>;

pub type StorageTagU8 = StorageTag<allocator<u8>, *mut u8>;

pub type StorageTagUsizeU8 = StorageTag<allocator<u8>, usize>;

pub type StorageTagI32 = StorageTag<usize, allocator<i32>>;

#[cfg(feature = "unittests")]
pub type StorageTagInstCond = StorageTag<usize, allocator<InstCond>>;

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
    pub _of: std::marker::PhantomData<(_Key, _Tp)>,
}

#[cfg(feature = "v8")]
pub type HashValueTypeU8 = __hash_value_type<*const WasmCode, UniqueArray<u8>>;

#[cfg(feature = "v8")]
pub type HashValueTypeBackingStore = __hash_value_type<*const rt::c_void, weak_ptr<BackingStore>>;

#[cfg(feature = "v8")]
pub type HashValueTypeWasmWrapperHandleSharedPtr = __hash_value_type<i32, shared_ptr<WasmWrapperHandle>>;

#[cfg(feature = "v8")]
pub type HashValueTypeInjectedScript = __hash_value_type<i32, shared_ptr<InjectedScript>>;

#[cfg(feature = "v8")]
pub type HashValueTypeInspectedContext = __hash_value_type<i32, shared_ptr<InspectedContext>>;

#[cfg(feature = "v8")]
pub type HashValueTypeAsyncStackTraceI32 = __hash_value_type<i32, weak_ptr<AsyncStackTrace>>;

#[cfg(feature = "v8")]
pub type HashValueTypeV8DebuggerBarrier = __hash_value_type<i32, weak_ptr<V8DebuggerBarrier>>;

#[cfg(feature = "v8")]
pub type HashValueTypeValue = __hash_value_type<i32, Global<Value>>;

#[cfg(feature = "v8")]
pub type HashValueTypeOpIndex =
    __hash_value_type<i32, DoublyThreadedList<SnapshotTableKeyKeyDataOpIndex_2, OffsetListTraits>>;

pub type HashValueTypeI32SmallVector = __hash_value_type<i32, SmallVector<i32, 32>>;

#[cfg(feature = "v8")]
pub type HashValueTypeObjectI32 = __hash_value_type<i32, Handle<Object>>;

#[cfg(feature = "v8")]
pub type HashValueTypeScopeInfoHandle = __hash_value_type<i32, Handle<ScopeInfo>>;

#[cfg(feature = "v8")]
pub type HashValueTypeScopeInfoTagged = __hash_value_type<i32, Tagged<ScopeInfo>>;

#[cfg(feature = "v8")]
pub type HashValueTypeValueNode = __hash_value_type<i32, SnapshotTableKey<*const ValueNode, NoKeyData>>;

#[cfg(feature = "v8")]
pub type HashValueTypeNodePtrI32 = __hash_value_type<pair<i32, i8>, *mut Node>;

pub type HashValueTypeI32I32 = __hash_value_type<pair<i32, i32>, i32>;

#[cfg(feature = "v8")]
pub type HashValueTypeNodePtrIsize = __hash_value_type<pair<isize, i8>, *mut Node>;

#[cfg(feature = "cctest")]
pub type HashValueTypeCcTest = __hash_value_type<basic_string<i8>, *mut CcTest>;

pub type HashValueTypeBool = __hash_value_type<basic_string<i8>, bool>;

pub type HashValueTypeF64 = __hash_value_type<basic_string<i8>, f64>;

pub type HashValueTypeI32String = __hash_value_type<basic_string<i8>, i32>;

#[cfg(feature = "redline")]
pub type HashValueTypeAction = __hash_value_type<basic_string<i8>, Action>;

#[cfg(feature = "torque_base")]
pub type HashValueTypeLocalLabel = __hash_value_type<basic_string<i8>, optional<*mut Binding<LocalLabel>>>;

#[cfg(feature = "torque_base")]
pub type HashValueTypeLocalValue = __hash_value_type<basic_string<i8>, optional<*mut Binding<LocalValue>>>;

pub type HashValueTypeStringString = __hash_value_type<basic_string<i8>, basic_string<i8>>;

#[cfg(feature = "unittests")]
pub type HashValueTypeCrashKeyStoreEntry = __hash_value_type<basic_string<i8>, UniquePtrCrashKeyStoreEntry>;

#[cfg(feature = "v8")]
pub type HashValueTypeFlag = __hash_value_type<basic_string<i8>, VectorFlagPtrAllocator>;

#[cfg(feature = "torque_base")]
pub type HashValueTypeDeclarable = __hash_value_type<basic_string<i8>, VectorDeclarablePtrAllocator>;

#[cfg(feature = "testing")]
pub type HashValueTypeTestSuite = __hash_value_type<basic_string<i8>, *mut TestSuite>;

pub type HashValueTypeUsizeString = __hash_value_type<basic_string<i8>, usize>;

#[cfg(feature = "shell")]
pub type HashValueTypeCounter = __hash_value_type<basic_string<i8>, *mut Counter>;

pub type HashValueTypeProfileDataFromFileInternal = __hash_value_type<basic_string<i8>, ProfileDataFromFileInternal>;

#[cfg(feature = "v8")]
pub type HashValueTypeInstanceType = __hash_value_type<basic_string<i8>, InstanceType>;

#[cfg(feature = "unittests")]
pub type HashValueTypeCachedKey = __hash_value_type<basic_string<i8>, CachedKey>;

pub type HashValueTypeBindingInfo = __hash_value_type<basic_string_view<i8, CharTraitsI8>, BindingInfo>;

#[cfg(feature = "v8")]
pub type HashValueTypeNodePtrValueNode = __hash_value_type<tuple_2<*mut ValueNode, i32>, *mut maglev_ir::Node>;

#[cfg(feature = "v8")]
pub type HashValueTypeCharacterRange = __hash_value_type<u32, *mut ZoneList<CharacterRange>>;

pub type HashValueTypeStringUsize = __hash_value_type<usize, basic_string<i8>>;

#[cfg(feature = "v8")]
pub type HashValueTypeAsyncStackTraceUsize = __hash_value_type<usize, weak_ptr<AsyncStackTrace>>;

#[cfg(feature = "v8")]
pub type HashValueTypeContext = __hash_value_type<usize, Global<Context>>;

#[cfg(feature = "shell")]
pub type HashValueTypeStringModule = __hash_value_type<Global<Module>, basic_string<i8>>;

#[cfg(feature = "shell")]
pub type HashValueTypeDelayedTaskRunner = __hash_value_type<*mut TaskRunner, weak_ptr<DelayedTaskRunner>>;

#[cfg(feature = "v8")]
pub type HashValueTypeU32 = __hash_value_type<StrongAlias<JSDispatchHandleAliasTag, u32>, u32>;

#[cfg(feature = "v8")]
pub type HashValueTypeUsizeHeapObject = __hash_value_type<Handle<HeapObject>, usize>;

#[cfg(feature = "v8")]
pub type HashValueTypeUnorderedStringSet = __hash_value_type<Handle<module::Module>, *mut UnorderedStringSet>;

#[cfg(feature = "v8")]
pub type HashValueTypeObjectString = __hash_value_type<Handle<String>, Handle<Object>>;

#[cfg(feature = "v8")]
pub type HashValueTypeModuleTypeIndex = __hash_value_type<Signature<ValueType>, ModuleTypeIndex>;

#[cfg(feature = "v8")]
pub type HashValueTypeI32FlatHashSet = __hash_value_type<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>;

#[cfg(feature = "v8")]
pub type HashValueTypeMap = __hash_value_type<TaggedHeapObject, Tagged<Map>>;

#[cfg(feature = "v8")]
pub type HashValueTypeJSObjectFieldStats = __hash_value_type<Tagged<Map>, JSObjectFieldStats>;

#[cfg(feature = "v8")]
pub type HashValueTypeNodePtrZoneVector = __hash_value_type<*mut Node, ZoneVector<*mut Node>>;

#[cfg(feature = "v8")]
pub type HashValueTypeGapJumpRecordRecord = __hash_value_type<RpoNumber, ZoneVector<GapJumpRecordRecord>>;

#[cfg(feature = "v8")]
pub type HashValueTypePackNode = __hash_value_type<OpIndex, ZoneVector<*mut PackNode>>;

#[cfg(feature = "v8")]
pub type HashValueTypeShufflePackNode = __hash_value_type<OpIndex, ZoneVector<*mut ShufflePackNode>>;

#[cfg(feature = "v8")]
pub type HashValueTypeWasmWrapperHandleWeakPtrImportWrapperCacheKey =
    __hash_value_type<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>;

#[cfg(feature = "v8")]
pub type HashValueTypeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey =
    __hash_value_type<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>;

#[cfg(feature = "v8")]
pub type HashValueTypeV8DebuggerScript = __hash_value_type<String16, shared_ptr<V8DebuggerScript>>;

#[cfg(feature = "v8")]
pub type HashValueTypeStackFrame = __hash_value_type<CachedStackFrameKey, weak_ptr<StackFrame>>;

#[cfg(feature = "v8")]
pub type HashValueTypeAsyncStackTraceVoid = __hash_value_type<*mut rt::c_void, weak_ptr<AsyncStackTrace>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __iterator_pair<A0> {
    _unknown: [u8; 0],
    pub _of: std::marker::PhantomData<A0>,
}

#[cfg(feature = "unittests")]
pub type IteratorPairBool = __iterator_pair<__bit_iterator<VectorBoolAllocator, true>>;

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
pub type ValueTypeObjectTemplate = __value_type<*mut WrapperTypeInfo, Global<ObjectTemplate>>;

#[cfg(feature = "torque_base")]
pub type ValueTypeSymbolFn = __value_type<Option<unsafe fn(*mut *const i8) -> bool>, Symbol>;

pub type ValueTypeStringBasicStringConst = __value_type<basic_string<i8>, basic_string<i8>>;

#[cfg(feature = "v8")]
pub type ValueTypeMeasureUnit = __value_type<basic_string<i8>, MeasureUnit>;

#[cfg(feature = "v8")]
pub type ValueTypeAstRawString = __value_type<*const AstRawString, pair<*const AstRawString, ScannerLocation>>;

#[cfg(feature = "torque_base")]
pub type ValueTypeStringBasicStringExternMacro = __value_type<*const ExternMacro, basic_string<i8>>;

#[cfg(feature = "testing")]
pub type ValueTypeDevToolsSession = __value_type<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>>;

pub type ValueTypeStringBasicStringI32 = __value_type<i32, basic_string<i8>>;

#[cfg(feature = "unittests")]
pub type ValueTypeI32MoveOnlyType = __value_type<i32, MoveOnlyType<i32>>;

#[cfg(feature = "v8")]
pub type ValueTypeScript = __value_type<i32, Handle<Script>>;

#[cfg(feature = "v8")]
pub type ValueTypeI32ZoneMapPtr = __value_type<i32, *mut ZoneMap<i32, *mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type ValueTypeNodePtrPersistentMapI32 = __value_type<i32, PersistentMap<*mut Node, FieldOrElementValue>>;

#[cfg(feature = "v8")]
pub type ValueTypeF64 = __value_type<pair<i32, String16>, f64>;

#[cfg(feature = "v8")]
pub type ValueTypeI32I32 = __value_type<pair<i32, String16>, i32>;

pub type ValueTypeI32Isize = __value_type<pair<isize, isize>, i32>;

#[cfg(feature = "shell")]
pub type ValueTypeModuleStringPair = __value_type<PairStringBasicStringModuleType, Global<Module>>;

#[cfg(feature = "shell")]
pub type ValueTypeObject = __value_type<PairStringBasicStringModuleType, Global<v8_object::Object>>;

pub type ValueTypeBool = __value_type<pair<usize, usize>, bool>;

pub type ValueTypeU32 = __value_type<pair<usize, usize>, u32>;

#[cfg(feature = "v8")]
pub type ValueTypeBranchCondition = __value_type<pair<*mut Node, usize>, BranchCondition>;

#[cfg(feature = "v8")]
pub type ValueTypeNodeWithType = __value_type<pair<*mut Node, usize>, NodeWithType>;

#[cfg(feature = "v8")]
pub type ValueTypeInstructionOperand = __value_type<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand>;

#[cfg(feature = "shell")]
pub type ValueTypeContext = __value_type<shared_ptr<Worker>, PairContextGlobalFunction>;

#[cfg(feature = "cctest")]
pub type ValueTypeCcTest = __value_type<basic_string<i8>, *mut CcTest>;

#[cfg(feature = "benchmarks")]
pub type ValueTypeCounterStat = __value_type<basic_string<i8>, CounterStat>;

#[cfg(feature = "unittests")]
pub type ValueTypeValue = __value_type<basic_string<i8>, value::Value>;

#[cfg(feature = "benchmarks")]
pub type ValueTypeCounter = __value_type<basic_string<i8>, counter::Counter>;

#[cfg(feature = "torque_base")]
pub type ValueTypeJsonObject = __value_type<basic_string<i8>, *const MapJsonValue>;

#[cfg(feature = "torque_base")]
pub type ValueTypeAggregateType = __value_type<basic_string<i8>, *const AggregateType>;

#[cfg(feature = "torque_base")]
pub type ValueTypeClassType = __value_type<basic_string<i8>, *const ClassType>;

pub type ValueTypeI32String = __value_type<basic_string<i8>, i32>;

#[cfg(feature = "redline")]
pub type ValueTypeSelectorRegistryEntry = __value_type<basic_string<i8>, SelectorRegistryEntry<Program>>;

#[cfg(feature = "redline")]
pub type ValueTypeSelectorRegistryEntry_2 = __value_type<basic_string<i8>, SelectorRegistryEntry<Generator>>;

#[cfg(feature = "redline")]
pub type ValueTypeSelectorRegistryEntry_3 = __value_type<basic_string<i8>, SelectorRegistryEntry<Mutator>>;

pub type ValueTypeStringMapUsize = __value_type<basic_string<i8>, MapUsizeString>;

#[cfg(feature = "torque_base")]
pub type ValueTypeStringMapSourcePosition = __value_type<basic_string<i8>, MapSourcePosition>;

pub type ValueTypeUsizePairString = __value_type<basic_string<i8>, pair<usize, usize>>;

#[cfg(feature = "torque_base")]
pub type ValueTypeAnnotationParameter = __value_type<basic_string<i8>, pair<AnnotationParameter, SourcePosition>>;

#[cfg(feature = "v8")]
pub type ValueTypeCalendar = __value_type<basic_string<i8>, UniquePtrCalendar>;

#[cfg(feature = "v8")]
pub type ValueTypeDateTimePatternGenerator = __value_type<basic_string<i8>, UniquePtrDateTimePatternGenerator>;

#[cfg(feature = "v8")]
pub type ValueTypeSimpleDateFormat = __value_type<basic_string<i8>, UniquePtrSimpleDateFormat>;

pub type ValueTypeI32VectorUniquePtr = __value_type<basic_string<i8>, UniquePtrI32Vector>;

pub type ValueTypeSyncPointState = __value_type<basic_string<i8>, UniquePtrSyncPointState>;

#[cfg(feature = "unittests")]
pub type ValueTypeGcHistogram = __value_type<basic_string<i8>, UniquePtrGcHistogram>;

#[cfg(feature = "torque_base")]
pub type ValueTypeExternMacro = __value_type<basic_string<i8>, VectorExternMacro>;

#[cfg(feature = "redline")]
pub type ValueTypeHit = __value_type<basic_string<i8>, VectorHit>;

#[cfg(feature = "testing")]
pub type ValueTypeTypeParameterizedTestSuiteInfo = __value_type<basic_string<i8>, TypeParameterizedTestSuiteInfo>;

pub type ValueTypeUsize = __value_type<basic_string<i8>, usize>;

pub type ValueTypeExportSnapshot = __value_type<basic_string<i8>, ExportSnapshot>;

#[cfg(feature = "unittests")]
pub type ValueTypeModuleStringBasicString = __value_type<basic_string<i8>, Global<Module>>;

pub type ValueTypeTimeTicks = __value_type<basic_string<i8>, TimeTicks>;

#[cfg(feature = "v8")]
pub type ValueTypeOrderedStats = __value_type<basic_string<i8>, OrderedStats>;

#[cfg(feature = "v8")]
pub type ValueTypePhaseStats = __value_type<basic_string<i8>, PhaseStats>;

#[cfg(feature = "cctest")]
pub type ValueTypeSymbolInfo = __value_type<basic_string<i8>, SymbolInfo>;

#[cfg(feature = "unittests")]
pub type ValueTypeCapturedOperation = __value_type<basic_string<i8>, CapturedOperation>;

#[cfg(feature = "torque_base")]
pub type ValueTypeBitFieldStructDeclaration = __value_type<basic_string<i8>, *mut BitFieldStructDeclaration>;

#[cfg(feature = "torque_base")]
pub type ValueTypeLocalValue = __value_type<basic_string<i8>, LocalValue>;

#[cfg(feature = "torque_base")]
pub type ValueTypeSourceId = __value_type<basic_string<i8>, SourceId>;

#[cfg(feature = "torque_base")]
pub type ValueTypeSourcePosition = __value_type<basic_string<i8>, SourcePosition>;

#[cfg(feature = "torque_base")]
pub type ValueTypeSymbolString = __value_type<basic_string<i8>, Symbol>;

#[cfg(feature = "torque_base")]
pub type ValueTypeVisitResult = __value_type<basic_string<i8>, VisitResult>;

#[cfg(feature = "torque_base")]
pub type ValueTypeJsonValue = __value_type<basic_string<i8>, JsonValue>;

#[cfg(feature = "unittests")]
pub type ValueTypeCanonicalTypeIndex = __value_type<basic_string<i8>, CanonicalTypeIndex>;

pub type ValueTypeI32StringView = __value_type<basic_string_view<i8, CharTraitsI8>, i32>;

#[cfg(feature = "testing")]
pub type ValueTypeModuleU16 = __value_type<VectorU16Allocator, Global<Module>>;

pub type ValueTypeStringBasicStringU32 = __value_type<u32, basic_string<i8>>;

#[cfg(feature = "v8")]
pub type ValueTypeInliningTree = __value_type<u32, Vector<*mut InliningTree>>;

#[cfg(feature = "v8")]
pub type ValueTypeNodePtrPersistentMapU32 = __value_type<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>;

#[cfg(feature = "v8")]
pub type ValueTypeNameMap = __value_type<u32, AdaptiveMap<WireBytesRef>>;

#[cfg(feature = "v8")]
pub type ValueTypeUsizePairUsize = __value_type<usize, pair<usize, *mut NativeModule>>;

#[cfg(feature = "unittests")]
pub type ValueTypeUsizeMoveOnlyType = __value_type<usize, MoveOnlyType<usize>>;

#[cfg(feature = "unittests")]
pub type ValueTypeStringBasicStringCrashKeyId = __value_type<CrashKeyId, basic_string<i8>>;

#[cfg(feature = "v8")]
pub type ValueTypeDefaultForegroundTaskRunner = __value_type<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>;

#[cfg(feature = "v8")]
pub type ValueTypeTree = __value_type<ConstVector<u32>, *mut Tree>;

#[cfg(feature = "v8")]
pub type ValueTypeMapRefZoneVector = __value_type<MapRef, ZoneVector<MapRef>>;

#[cfg(feature = "v8")]
pub type ValueTypeMapRefZoneCompactSet = __value_type<*mut Node, ZoneCompactSet<MapRef>>;

#[cfg(feature = "v8")]
pub type ValueTypeNodePtrZoneVector = __value_type<*mut Node, ZoneVector<*mut Node>>;

#[cfg(feature = "v8")]
pub type ValueTypeNodePtrPersistentMapNodeFieldInfo =
    __value_type<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>;

#[cfg(feature = "v8")]
pub type ValueTypeNodePtrPersistentMapNodeFieldOrElementValue =
    __value_type<*mut Node, PersistentMap<*mut Node, FieldOrElementValue>>;

#[cfg(feature = "v8")]
pub type ValueTypeInlinedAllocation = __value_type<*mut InlinedAllocation, SmallZoneVector<*mut InlinedAllocation, 2>>;

#[cfg(feature = "v8")]
pub type ValueTypeI32ZoneListPtr = __value_type<*mut Capture, *mut ZoneList<i32>>;

pub type ValueTypeStringBasicStringDefinitionLocation = __value_type<DefinitionLocation, basic_string<i8>>;

#[cfg(feature = "torque_base")]
pub type ValueTypePublishDiagnosticsNotification = __value_type<SourceId, RequestVtable<PublishDiagnosticsParams>>;

#[cfg(feature = "unittests")]
pub type ValueTypeI8 = __value_type<ShuffleKey, array<i8, 16>>;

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
    pub _of: std::marker::PhantomData<BaseT>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevReducerLazyDeoptFrameScope<BaseT> {
    _unknown: [u8; 0],
    pub _of: std::marker::PhantomData<BaseT>,
}
