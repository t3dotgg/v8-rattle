// From gen/tools/debug_helper/heap-constants-gen.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::string::string;
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::tools::debug_helper::debug_helper::HeapAddresses;

pub unsafe fn FindKnownObjectInMapSpace(ret: *mut string, offset: usize) {
    string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
}

pub unsafe fn FindKnownObjectInOldSpace(ret: *mut string, offset: usize) {
    match offset {
        17 => {
            string::ctor_0(ret, c"EmptyScript".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        93 => {
            string::ctor_0(ret, c"NoElementsProtector".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        113 => {
            string::ctor_0(ret, c"MegaDOMProtector".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        133 => {
            string::ctor_0(ret, c"NoProfilingProtector".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        153 => {
            string::ctor_0(ret, c"NoUndetectableObjectsProtector".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        173 => {
            string::ctor_0(ret, c"IsConcatSpreadableProtector".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        193 => {
            string::ctor_0(ret, c"ArraySpeciesProtector".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        213 => {
            string::ctor_0(ret, c"TypedArraySpeciesProtector".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        233 => {
            string::ctor_0(ret, c"NoDateTimeConfigurationChangeProtector".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        253 => {
            string::ctor_0(ret, c"PromiseSpeciesProtector".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        273 => {
            string::ctor_0(ret, c"RegExpSpeciesProtector".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        293 => {
            string::ctor_0(ret, c"StringLengthProtector".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        313 => {
            string::ctor_0(ret, c"ArrayIteratorProtector".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        333 => {
            string::ctor_0(ret, c"ArrayBufferDetachingProtector".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        353 => {
            string::ctor_0(ret, c"ArrayBufferMutableProtector".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        373 => {
            string::ctor_0(ret, c"PromiseHookProtector".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        393 => {
            string::ctor_0(ret, c"PromiseResolveProtector".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        413 => {
            string::ctor_0(ret, c"MapIteratorProtector".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        433 => {
            string::ctor_0(ret, c"PromiseThenProtector".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        453 => {
            string::ctor_0(ret, c"SetIteratorProtector".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        473 => {
            string::ctor_0(ret, c"StringIteratorProtector".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        493 => {
            string::ctor_0(ret, c"StringWrapperToPrimitiveProtector".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        513 => {
            string::ctor_0(ret, c"NumberStringNotRegexpLikeProtector".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        533 => {
            string::ctor_0(ret, c"StringSplitCache".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        1565 => {
            string::ctor_0(ret, c"RegExpMultipleCache".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2597 => {
            string::ctor_0(ret, c"RegExpMatchGlobalAtomCache".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2621 => {
            string::ctor_0(ret, c"BuiltinsConstantsTable".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        _ => {
            string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        }
    }
}

pub unsafe fn FindKnownObjectInReadOnlySpace(ret: *mut string, offset: usize) {
    match offset {
        141 => {
            string::ctor_0(ret, c"SharedSeqTwoByteStringMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        181 => {
            string::ctor_0(ret, c"SharedSeqOneByteStringMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        221 => {
            string::ctor_0(ret, c"SeqTwoByteStringMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        261 => {
            string::ctor_0(ret, c"SeqOneByteStringMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        301 => {
            string::ctor_0(ret, c"InternalizedTwoByteStringMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        341 => {
            string::ctor_0(ret, c"InternalizedOneByteStringMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        381 => {
            string::ctor_0(ret, c"ExternalInternalizedTwoByteStringMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        421 => {
            string::ctor_0(ret, c"ExternalInternalizedOneByteStringMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        461 => {
            string::ctor_0(ret, c"UncachedExternalInternalizedTwoByteStringMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        501 => {
            string::ctor_0(ret, c"UncachedExternalInternalizedOneByteStringMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        541 => {
            string::ctor_0(ret, c"UncachedExternalTwoByteStringMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        581 => {
            string::ctor_0(ret, c"UncachedExternalOneByteStringMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        621 => {
            string::ctor_0(ret, c"SharedUncachedExternalTwoByteStringMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        661 => {
            string::ctor_0(ret, c"SharedUncachedExternalOneByteStringMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        701 => {
            string::ctor_0(ret, c"SharedExternalTwoByteStringMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        741 => {
            string::ctor_0(ret, c"SharedExternalOneByteStringMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        781 => {
            string::ctor_0(ret, c"ExternalTwoByteStringMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        821 => {
            string::ctor_0(ret, c"ExternalOneByteStringMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        861 => {
            string::ctor_0(ret, c"ConsTwoByteStringMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        901 => {
            string::ctor_0(ret, c"ConsOneByteStringMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        941 => {
            string::ctor_0(ret, c"SlicedTwoByteStringMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        981 => {
            string::ctor_0(ret, c"SlicedOneByteStringMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        1021 => {
            string::ctor_0(ret, c"ThinTwoByteStringMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        1061 => {
            string::ctor_0(ret, c"ThinOneByteStringMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        1101 => {
            string::ctor_0(ret, c"SymbolMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        1141 => {
            string::ctor_0(ret, c"MetaMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        1181 => {
            string::ctor_0(ret, c"UndefinedMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        1221 => {
            string::ctor_0(ret, c"NullMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        1261 => {
            string::ctor_0(ret, c"BooleanMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        1301 => {
            string::ctor_0(ret, c"HeapNumberMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        1341 => {
            string::ctor_0(ret, c"BigIntMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        1381 => {
            string::ctor_0(ret, c"FreeSpaceMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        1421 => {
            string::ctor_0(ret, c"OnePointerFillerMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        1461 => {
            string::ctor_0(ret, c"TwoPointerFillerMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        1501 => {
            string::ctor_0(ret, c"FixedArrayMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        1541 => {
            string::ctor_0(ret, c"TrustedFixedArrayMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        1581 => {
            string::ctor_0(ret, c"ProtectedFixedArrayMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        1621 => {
            string::ctor_0(ret, c"WeakFixedArrayMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        1661 => {
            string::ctor_0(ret, c"WeakHomomorphicFixedArrayMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        1701 => {
            string::ctor_0(ret, c"TrustedWeakFixedArrayMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        1741 => {
            string::ctor_0(ret, c"ProtectedWeakFixedArrayMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        1781 => {
            string::ctor_0(ret, c"WeakArrayListMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        1821 => {
            string::ctor_0(ret, c"FixedCOWArrayMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        1861 => {
            string::ctor_0(ret, c"DescriptorArrayMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        1901 => {
            string::ctor_0(ret, c"HoleMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        1941 => {
            string::ctor_0(ret, c"CallSiteInfoMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        1981 => {
            string::ctor_0(ret, c"EnumCacheMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2077 => {
            string::ctor_0(ret, c"ScopeInfoMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2117 => {
            string::ctor_0(ret, c"ModuleInfoMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2157 => {
            string::ctor_0(ret, c"ClosureFeedbackCellArrayMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2197 => {
            string::ctor_0(ret, c"FeedbackVectorMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2237 => {
            string::ctor_0(ret, c"ForeignMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2277 => {
            string::ctor_0(ret, c"TrustedForeignMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2317 => {
            string::ctor_0(ret, c"HashSeedWrapperMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2357 => {
            string::ctor_0(ret, c"MegaDomHandlerMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2397 => {
            string::ctor_0(ret, c"FixedDoubleArrayMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2437 => {
            string::ctor_0(ret, c"FeedbackMetadataArrayMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2477 => {
            string::ctor_0(ret, c"ByteArrayMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2517 => {
            string::ctor_0(ret, c"TrustedByteArrayMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2557 => {
            string::ctor_0(ret, c"BytecodeArrayMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2597 => {
            string::ctor_0(ret, c"PropertyArrayMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2637 => {
            string::ctor_0(ret, c"SmallOrderedHashMapMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2677 => {
            string::ctor_0(ret, c"SmallOrderedHashSetMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2717 => {
            string::ctor_0(ret, c"SmallOrderedNameDictionaryMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2757 => {
            string::ctor_0(ret, c"InstructionStreamMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2797 => {
            string::ctor_0(ret, c"CellMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2845 => {
            string::ctor_0(ret, c"GlobalPropertyCellMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2885 => {
            string::ctor_0(ret, c"ContextCellMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2925 => {
            string::ctor_0(ret, c"NoClosuresCellMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2965 => {
            string::ctor_0(ret, c"OneClosureCellMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        3005 => {
            string::ctor_0(ret, c"ManyClosuresCellMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        3045 => {
            string::ctor_0(ret, c"TransitionArrayMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        3085 => {
            string::ctor_0(ret, c"HashTableMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        3125 => {
            string::ctor_0(ret, c"OrderedNameDictionaryMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        3165 => {
            string::ctor_0(ret, c"NameDictionaryMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        3205 => {
            string::ctor_0(ret, c"SwissNameDictionaryMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        3245 => {
            string::ctor_0(ret, c"GlobalDictionaryMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        3285 => {
            string::ctor_0(ret, c"NumberDictionaryMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        3325 => {
            string::ctor_0(ret, c"RegisteredSymbolTableMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        3365 => {
            string::ctor_0(ret, c"ArrayListMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        3405 => {
            string::ctor_0(ret, c"AccessorInfoMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        3445 => {
            string::ctor_0(ret, c"InterceptorInfoMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        3485 => {
            string::ctor_0(ret, c"PreparseDataMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        3525 => {
            string::ctor_0(ret, c"SharedFunctionInfoMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        3565 => {
            string::ctor_0(ret, c"CodeMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4073 => {
            string::ctor_0(ret, c"PromiseFulfillReactionJobTaskMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4113 => {
            string::ctor_0(ret, c"PromiseRejectReactionJobTaskMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4153 => {
            string::ctor_0(ret, c"AsyncResumeTaskMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4193 => {
            string::ctor_0(ret, c"CallableTaskMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4233 => {
            string::ctor_0(ret, c"CallbackTaskMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4273 => {
            string::ctor_0(ret, c"PromiseResolveThenableJobTaskMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4313 => {
            string::ctor_0(ret, c"AccessCheckInfoMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4353 => {
            string::ctor_0(ret, c"AccessorPairMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4393 => {
            string::ctor_0(ret, c"AliasedArgumentsEntryMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4433 => {
            string::ctor_0(ret, c"ArrayBoilerplateDescriptionMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4473 => {
            string::ctor_0(ret, c"AsyncGeneratorRequestMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4513 => {
            string::ctor_0(ret, c"BreakPointMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4553 => {
            string::ctor_0(ret, c"BreakPointInfoMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4593 => {
            string::ctor_0(ret, c"BytecodeWrapperMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4633 => {
            string::ctor_0(ret, c"ClassBoilerplateMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4673 => {
            string::ctor_0(ret, c"ClassPositionsMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4713 => {
            string::ctor_0(ret, c"CodeWrapperMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4753 => {
            string::ctor_0(ret, c"DebugScriptScopeInfoMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4793 => {
            string::ctor_0(ret, c"ErrorStackDataMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4833 => {
            string::ctor_0(ret, c"ForInEnumeratorHolderMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4873 => {
            string::ctor_0(ret, c"FunctionTemplateRareDataMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4913 => {
            string::ctor_0(ret, c"ModuleRequestMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4953 => {
            string::ctor_0(ret, c"PromiseCapabilityMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4993 => {
            string::ctor_0(ret, c"PromiseReactionMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        5033 => {
            string::ctor_0(ret, c"PropertyDescriptorObjectMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        5073 => {
            string::ctor_0(ret, c"PrototypeInfoMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        5113 => {
            string::ctor_0(ret, c"PrototypeSharedClosureInfoMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        5153 => {
            string::ctor_0(ret, c"RegExpBoilerplateDescriptionMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        5193 => {
            string::ctor_0(ret, c"RegExpDataWrapperMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        5233 => {
            string::ctor_0(ret, c"ScriptMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        5273 => {
            string::ctor_0(ret, c"ScriptOrModuleMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        5313 => {
            string::ctor_0(ret, c"SourceTextModuleInfoEntryMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        5353 => {
            string::ctor_0(ret, c"StackFrameInfoMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        5393 => {
            string::ctor_0(ret, c"StackTraceInfoMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        5433 => {
            string::ctor_0(ret, c"TemplateObjectDescriptionMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        5473 => {
            string::ctor_0(ret, c"Tuple2Map".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        5513 => {
            string::ctor_0(ret, c"WasmExceptionTagMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        5553 => {
            string::ctor_0(ret, c"AllocationSiteMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        5593 => {
            string::ctor_0(ret, c"LoadHandler1Map".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        5633 => {
            string::ctor_0(ret, c"LoadHandler2Map".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        5673 => {
            string::ctor_0(ret, c"LoadHandler3Map".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        5713 => {
            string::ctor_0(ret, c"LoadHandler4Map".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        5753 => {
            string::ctor_0(ret, c"LoadHandler5Map".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        5793 => {
            string::ctor_0(ret, c"StoreHandler0Map".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        5833 => {
            string::ctor_0(ret, c"StoreHandler1Map".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        5873 => {
            string::ctor_0(ret, c"StoreHandler2Map".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        5913 => {
            string::ctor_0(ret, c"StoreHandler3Map".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        5953 => {
            string::ctor_0(ret, c"UninitializedHeapNumberMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        5993 => {
            string::ctor_0(ret, c"TurboshaftWord32SetTypeMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        6033 => {
            string::ctor_0(ret, c"TurboshaftWord64SetTypeMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        6073 => {
            string::ctor_0(ret, c"TurboshaftFloat64SetTypeMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        6113 => {
            string::ctor_0(ret, c"OnHeapBasicBlockProfilerDataMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        6153 => {
            string::ctor_0(ret, c"TurbofanBitsetTypeMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        6193 => {
            string::ctor_0(ret, c"TurbofanUnionTypeMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        6233 => {
            string::ctor_0(ret, c"TurbofanRangeTypeMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        6273 => {
            string::ctor_0(ret, c"TurbofanHeapConstantTypeMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        6313 => {
            string::ctor_0(ret, c"TurbofanOtherNumberConstantTypeMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        6353 => {
            string::ctor_0(ret, c"TurboshaftWord32RangeTypeMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        6393 => {
            string::ctor_0(ret, c"TurboshaftWord64RangeTypeMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        6433 => {
            string::ctor_0(ret, c"TurboshaftFloat64RangeTypeMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        6473 => {
            string::ctor_0(ret, c"SortStateMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        6513 => {
            string::ctor_0(ret, c"WasmFastApiCallDataMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        6553 => {
            string::ctor_0(ret, c"WasmStringViewIterMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        6593 => {
            string::ctor_0(ret, c"OrderedHashMapMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        6633 => {
            string::ctor_0(ret, c"OrderedHashSetMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        6673 => {
            string::ctor_0(ret, c"SimpleNumberDictionaryMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        6713 => {
            string::ctor_0(ret, c"SimpleNameDictionaryMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        6753 => {
            string::ctor_0(ret, c"NameToIndexHashTableMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        6793 => {
            string::ctor_0(ret, c"DoubleStringCacheMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        6833 => {
            string::ctor_0(ret, c"EmbedderDataArrayMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        6873 => {
            string::ctor_0(ret, c"EphemeronHashTableMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        6913 => {
            string::ctor_0(ret, c"ScriptContextTableMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        6953 => {
            string::ctor_0(ret, c"SloppyArgumentsElementsMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        6993 => {
            string::ctor_0(ret, c"ObjectBoilerplateDescriptionMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        7033 => {
            string::ctor_0(ret, c"CoverageInfoMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        7073 => {
            string::ctor_0(ret, c"RegExpMatchInfoMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        7113 => {
            string::ctor_0(ret, c"RegExpDataMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        7153 => {
            string::ctor_0(ret, c"AtomRegExpDataMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        7193 => {
            string::ctor_0(ret, c"IrRegExpDataMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        7233 => {
            string::ctor_0(ret, c"SourceTextModuleMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        7273 => {
            string::ctor_0(ret, c"SyntheticModuleMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        7313 => {
            string::ctor_0(ret, c"WasmImportDataMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        7353 => {
            string::ctor_0(ret, c"WasmCapiFunctionDataMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        7393 => {
            string::ctor_0(ret, c"WasmExportedFunctionDataMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        7433 => {
            string::ctor_0(ret, c"WasmInternalFunctionMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        7473 => {
            string::ctor_0(ret, c"WasmFuncRefMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        7513 => {
            string::ctor_0(ret, c"WasmResumeDataMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        7553 => {
            string::ctor_0(ret, c"WasmSuspenderObjectMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        7593 => {
            string::ctor_0(ret, c"WasmContinuationObjectMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        7633 => {
            string::ctor_0(ret, c"WasmStackObjectMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        7673 => {
            string::ctor_0(ret, c"WasmTypeInfoMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        7713 => {
            string::ctor_0(ret, c"WasmNullMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        7753 => {
            string::ctor_0(ret, c"WasmTrustedInstanceDataMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        7793 => {
            string::ctor_0(ret, c"WasmDispatchTableMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        7833 => {
            string::ctor_0(ret, c"WasmDispatchTableForImportsMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        7873 => {
            string::ctor_0(ret, c"WeakCellMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        7913 => {
            string::ctor_0(ret, c"DictionaryTemplateInfoMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        7953 => {
            string::ctor_0(ret, c"FunctionTemplateInfoMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        7993 => {
            string::ctor_0(ret, c"ObjectTemplateInfoMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        8033 => {
            string::ctor_0(ret, c"InterpreterDataMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        8073 => {
            string::ctor_0(ret, c"DebugInfoMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        8113 => {
            string::ctor_0(ret, c"UncompiledDataWithoutPreparseDataMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        8153 => {
            string::ctor_0(ret, c"UncompiledDataWithPreparseDataMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        8193 => {
            string::ctor_0(ret, c"UncompiledDataWithoutPreparseDataWithJobMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        8233 => {
            string::ctor_0(ret, c"UncompiledDataWithPreparseDataAndJobMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        8273 => {
            string::ctor_0(ret, c"SharedFunctionInfoWrapperMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        196609 => {
            string::ctor_0(ret, c"JSMessageObjectMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        196649 => {
            string::ctor_0(ret, c"ExternalMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        196689 => {
            string::ctor_0(ret, c"CppHeapExternalMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        196729 => {
            string::ctor_0(ret, c"CppGCManagedBaseMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        17 => {
            string::ctor_0(ret, c"UndefinedValue".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        45 => {
            string::ctor_0(ret, c"NullValue".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        73 => {
            string::ctor_0(ret, c"empty_string".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        85 => {
            string::ctor_0(ret, c"FalseValue".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        113 => {
            string::ctor_0(ret, c"TrueValue".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2021 => {
            string::ctor_0(ret, c"EmptyFixedArray".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2029 => {
            string::ctor_0(ret, c"EmptyWeakFixedArray".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2037 => {
            string::ctor_0(ret, c"EmptyWeakArrayList".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2049 => {
            string::ctor_0(ret, c"EmptyEnumCache".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2061 => {
            string::ctor_0(ret, c"EmptyDescriptorArray".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        2837 => {
            string::ctor_0(ret, c"InvalidPrototypeValidityCell".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        3605 => {
            string::ctor_0(ret, c"HashSeed".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        3641 => {
            string::ctor_0(ret, c"prototype_string".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        3665 => {
            string::ctor_0(ret, c"name_string".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        3681 => {
            string::ctor_0(ret, c"length_string".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        3869 => {
            string::ctor_0(ret, c"EmptyPropertyDictionary".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        3913 => {
            string::ctor_0(ret, c"EmptyOrderedPropertyDictionary".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        3937 => {
            string::ctor_0(ret, c"EmptyByteArray".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        3945 => {
            string::ctor_0(ret, c"EmptyScopeInfo".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        3969 => {
            string::ctor_0(ret, c"EmptyPropertyArray".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        3977 => {
            string::ctor_0(ret, c"UndefinedContextCell".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4001 => {
            string::ctor_0(ret, c"MinusZeroValue".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4013 => {
            string::ctor_0(ret, c"NanValue".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4025 => {
            string::ctor_0(ret, c"UndefinedNanValue".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4037 => {
            string::ctor_0(ret, c"HoleNanValue".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4049 => {
            string::ctor_0(ret, c"InfinityValue".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        4061 => {
            string::ctor_0(ret, c"MinusInfinityValue".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        8313 => {
            string::ctor_0(ret, c"MaxSafeInteger".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        8325 => {
            string::ctor_0(ret, c"MaxUInt32".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        8337 => {
            string::ctor_0(ret, c"SmiMinValue".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        8349 => {
            string::ctor_0(ret, c"SmiMaxValuePlusOne".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        8361 => {
            string::ctor_0(ret, c"EmptyArrayList".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        8373 => {
            string::ctor_0(ret, c"EmptyObjectBoilerplateDescription".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        8389 => {
            string::ctor_0(ret, c"EmptyArrayBoilerplateDescription".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        8401 => {
            string::ctor_0(ret, c"EmptyClosureFeedbackCellArray".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        8421 => {
            string::ctor_0(ret, c"EmptySwissPropertyDictionary".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        24201 => {
            string::ctor_0(ret, c"EmptySlowElementDictionary".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        24237 => {
            string::ctor_0(ret, c"EmptySymbolTable".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        24265 => {
            string::ctor_0(ret, c"EmptyOrderedHashMap".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        24285 => {
            string::ctor_0(ret, c"EmptyOrderedHashSet".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        24305 => {
            string::ctor_0(ret, c"EmptyFeedbackMetadata".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        24317 => {
            string::ctor_0(ret, c"GlobalThisBindingScopeInfo".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        24349 => {
            string::ctor_0(ret, c"EmptyFunctionScopeInfo".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        24389 => {
            string::ctor_0(ret, c"NativeScopeInfo".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        24413 => {
            string::ctor_0(ret, c"ShadowRealmScopeInfo".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        24437 => {
            string::ctor_0(ret, c"ManyClosuresCell".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        24453 => {
            string::ctor_0(ret, c"PreallocatedNumberStringTable".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        65533 => {
            string::ctor_0(ret, c"BasicBlockCountersMarker".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        196605 => {
            string::ctor_0(ret, c"SelfReferenceMarker".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        131073 => {
            string::ctor_0(ret, c"WasmNull".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        196769 => {
            string::ctor_0(ret, c"NoOpNamedInterceptorInfo".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        196853 => {
            string::ctor_0(ret, c"NoOpIndexedInterceptorInfo".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        223105 => {
            string::ctor_0(ret, c"AsyncFunctionAwaitRejectClosureSharedFun".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        223153 => {
            string::ctor_0(ret, c"AsyncFunctionAwaitResolveClosureSharedFun".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        223201 => {
            string::ctor_0(ret, c"AsyncGeneratorAwaitResolveClosureSharedFun".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        223249 => {
            string::ctor_0(ret, c"AsyncGeneratorAwaitRejectClosureSharedFun".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        223297 => {
            string::ctor_0(
                ret,
                c"AsyncGeneratorYieldWithAwaitResolveClosureSharedFun".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
        }
        223345 => {
            string::ctor_0(ret, c"AsyncGeneratorReturnResolveClosureSharedFun".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        223393 => {
            string::ctor_0(
                ret,
                c"AsyncGeneratorReturnClosedResolveClosureSharedFun".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
        }
        223441 => {
            string::ctor_0(
                ret,
                c"AsyncGeneratorReturnClosedRejectClosureSharedFun".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
        }
        223489 => {
            string::ctor_0(ret, c"AsyncIteratorValueUnwrapSharedFun".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        223537 => {
            string::ctor_0(
                ret,
                c"AsyncIteratorPrototypeAsyncDisposeResolveClosureSharedFun".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
        }
        223585 => {
            string::ctor_0(
                ret,
                c"AsyncFromSyncIteratorCloseSyncAndRethrowSharedFun".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
        }
        223633 => {
            string::ctor_0(ret, c"PromiseCapabilityDefaultResolveSharedFun".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        223681 => {
            string::ctor_0(ret, c"PromiseCapabilityDefaultRejectSharedFun".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        223729 => {
            string::ctor_0(ret, c"PromiseGetCapabilitiesExecutorSharedFun".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        223777 => {
            string::ctor_0(ret, c"PromiseThenFinallySharedFun".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        223825 => {
            string::ctor_0(ret, c"PromiseCatchFinallySharedFun".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        223873 => {
            string::ctor_0(ret, c"PromiseValueThunkFinallySharedFun".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        223921 => {
            string::ctor_0(ret, c"PromiseThrowerFinallySharedFun".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        223969 => {
            string::ctor_0(ret, c"PromiseAllResolveElementClosureSharedFun".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        224017 => {
            string::ctor_0(
                ret,
                c"PromiseAllSettledResolveElementClosureSharedFun".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
        }
        224065 => {
            string::ctor_0(ret, c"PromiseAllSettledRejectElementClosureSharedFun".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        224113 => {
            string::ctor_0(ret, c"PromiseAnyRejectElementClosureSharedFun".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        224161 => {
            string::ctor_0(ret, c"ProxyRevokeSharedFun".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        224209 => {
            string::ctor_0(ret, c"ShadowRealmImportValueFulfilledSharedFun".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        224257 => {
            string::ctor_0(ret, c"SourceTextModuleExecuteAsyncModuleFulfilledSFI".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        224305 => {
            string::ctor_0(ret, c"SourceTextModuleExecuteAsyncModuleRejectedSFI".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        224353 => {
            string::ctor_0(ret, c"ArrayFromAsyncIterableOnFulfilledSharedFun".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        224401 => {
            string::ctor_0(ret, c"ArrayFromAsyncIterableOnRejectedSharedFun".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        224449 => {
            string::ctor_0(ret, c"ArrayFromAsyncArrayLikeOnFulfilledSharedFun".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        224497 => {
            string::ctor_0(ret, c"ArrayFromAsyncArrayLikeOnRejectedSharedFun".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        224545 => {
            string::ctor_0(ret, c"AsyncDisposableStackOnFulfilledSharedFun".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        224593 => {
            string::ctor_0(ret, c"AsyncDisposableStackOnRejectedSharedFun".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        224641 => {
            string::ctor_0(ret, c"AsyncDisposeFromSyncDisposeSharedFun".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        224689 => {
            string::ctor_0(ret, c"ArgumentsIteratorAccessor".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        224713 => {
            string::ctor_0(ret, c"ArrayLengthAccessor".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        224737 => {
            string::ctor_0(ret, c"BoundFunctionLengthAccessor".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        224761 => {
            string::ctor_0(ret, c"BoundFunctionNameAccessor".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        224785 => {
            string::ctor_0(ret, c"FunctionNameAccessor".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        224809 => {
            string::ctor_0(ret, c"FunctionLengthAccessor".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        224833 => {
            string::ctor_0(ret, c"FunctionPrototypeAccessor".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        224857 => {
            string::ctor_0(ret, c"ModuleNamespaceEntryAccessor".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        224881 => {
            string::ctor_0(ret, c"StringLengthAccessor".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        224905 => {
            string::ctor_0(ret, c"ValueUnavailableAccessor".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        224929 => {
            string::ctor_0(ret, c"WrappedFunctionLengthAccessor".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        224953 => {
            string::ctor_0(ret, c"WrappedFunctionNameAccessor".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        224977 => {
            string::ctor_0(ret, c"InstantiateLazyClosureAccessor".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        _ => {
            string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        }
    }
}

pub unsafe fn FindKnownMapInstanceTypeInMapSpace(offset: usize) -> i32 { -1 }

pub unsafe fn FindKnownMapInstanceTypeInOldSpace(offset: usize) -> i32 { -1 }

pub unsafe fn FindKnownMapInstanceTypeInReadOnlySpace(offset: usize) -> i32 {
    match offset {
        141 => 96,
        181 => 104,
        221 => 64,
        261 => 72,
        301 => 0,
        341 => 8,
        381 => 2,
        421 => 10,
        461 => 18,
        501 => 26,
        541 => 82,
        581 => 90,
        621 => 114,
        661 => 122,
        701 => 98,
        741 => 106,
        781 => 66,
        821 => 74,
        861 => 65,
        901 => 73,
        941 => 67,
        981 => 75,
        1021 => 69,
        1061 => 77,
        1101 => 128,
        1141 => 202,
        1181 => 131,
        1221 => 131,
        1261 => 131,
        1301 => 130,
        1341 => 129,
        1381 => 270,
        1421 => 269,
        1461 => 269,
        1501 => 205,
        1541 => 195,
        1581 => 192,
        1621 => 218,
        1661 => 226,
        1701 => 196,
        1741 => 193,
        1781 => 293,
        1821 => 205,
        1861 => 264,
        1901 => 272,
        1941 => 148,
        1981 => 153,
        2077 => 279,
        2117 => 205,
        2157 => 221,
        2197 => 268,
        2237 => 204,
        2277 => 199,
        2317 => 271,
        2357 => 274,
        2397 => 222,
        2437 => 267,
        2477 => 220,
        2517 => 194,
        2557 => 184,
        2597 => 277,
        2637 => 248,
        2677 => 249,
        2717 => 250,
        2757 => 197,
        2797 => 259,
        2845 => 278,
        2885 => 260,
        2925 => 155,
        2965 => 155,
        3005 => 155,
        3045 => 219,
        3085 => 206,
        3125 => 217,
        3165 => 209,
        3205 => 283,
        3245 => 208,
        3285 => 211,
        3325 => 212,
        3365 => 258,
        3405 => 256,
        3445 => 273,
        3485 => 276,
        3525 => 281,
        3565 => 185,
        4073 => 132,
        4113 => 133,
        4153 => 134,
        4193 => 135,
        4233 => 136,
        4273 => 137,
        4313 => 140,
        4353 => 141,
        4393 => 142,
        4433 => 143,
        4473 => 144,
        4513 => 145,
        4553 => 146,
        4593 => 147,
        4633 => 149,
        4673 => 150,
        4713 => 151,
        4753 => 152,
        4793 => 154,
        4833 => 156,
        4873 => 157,
        4913 => 158,
        4953 => 159,
        4993 => 160,
        5033 => 161,
        5073 => 162,
        5113 => 163,
        5153 => 164,
        5193 => 165,
        5233 => 166,
        5273 => 167,
        5313 => 168,
        5353 => 169,
        5393 => 170,
        5433 => 171,
        5473 => 172,
        5513 => 173,
        5553 => 257,
        5593 => 138,
        5633 => 138,
        5673 => 138,
        5713 => 138,
        5753 => 138,
        5793 => 139,
        5833 => 139,
        5873 => 139,
        5913 => 139,
        5953 => 284,
        5993 => 240,
        6033 => 242,
        6073 => 238,
        6113 => 275,
        6153 => 243,
        6193 => 247,
        6233 => 246,
        6273 => 244,
        6313 => 245,
        6353 => 239,
        6393 => 241,
        6433 => 237,
        6473 => 282,
        6513 => 286,
        6553 => 291,
        6593 => 215,
        6633 => 216,
        6673 => 214,
        6713 => 213,
        6753 => 210,
        6793 => 265,
        6833 => 266,
        6873 => 207,
        6913 => 280,
        6953 => 225,
        6993 => 223,
        7033 => 261,
        7073 => 224,
        7113 => 178,
        7153 => 179,
        7193 => 180,
        7233 => 254,
        7273 => 255,
        7313 => 201,
        7353 => 182,
        7393 => 183,
        7433 => 189,
        7473 => 287,
        7513 => 289,
        7553 => 190,
        7593 => 285,
        7633 => 290,
        7673 => 292,
        7713 => 288,
        7753 => 191,
        7793 => 188,
        7833 => 200,
        7873 => 294,
        7913 => 253,
        7953 => 251,
        7993 => 252,
        8033 => 187,
        8073 => 186,
        8113 => 176,
        8153 => 174,
        8193 => 177,
        8233 => 175,
        8273 => 198,
        196609 => 2134,
        196649 => 2130,
        196689 => 263,
        196729 => 262,
        _ => -1,
    }
}

pub unsafe fn FillInUnknownHeapAddresses(heap_addresses: *mut HeapAddresses, any_uncompressed_ptr: usize) {
    if (*heap_addresses).any_heap_pointer == 0 {
        (*heap_addresses).any_heap_pointer = any_uncompressed_ptr;
    }
    if (*heap_addresses).old_space_first_page == 0 {
        (*heap_addresses).old_space_first_page =
            V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(16777216);
    }
    if (*heap_addresses).read_only_space_first_page == 0 {
        (*heap_addresses).read_only_space_first_page =
            V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(0);
    }
}
