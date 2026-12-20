// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-coverage.cc, src/debug/debug-coverage.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::sort::{__Cr_sort_T_T_fn_946_1f387, sort_bcb0};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::unique_ptr::unique_ptr_Coverage;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector::{
    vector_CoverageBlock, vector_CoverageFunction, vector_CoverageScript, vector_ElementOfImplCorpusType,
    vector_Handle_JSFunction, vector_Handle_Script, vector_SharedFunctionInfoAndCount, vector_string,
};
use crate::lib::string::string;
use crate::opaque::{AllowAllocationTag, HeapObjectSizeTag};
use crate::src::ast::ast_source_ranges::SourceRange;
use crate::src::base::hashmap::{
    DefaultAllocationPolicy, KeyEqualityMatcher, TemplateHashMapImpl_6320, kDefaultHashMapCapacity,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{kNoSourcePosition, kRelaxedStore};
use crate::src::debug::debug::Debug;
use crate::src::debug::interface_types::{CoverageMode, coverage_mode};
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::execution::frames::{JavaScriptFrame, JavaScriptStackFrameIterator};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::tiering_manager::TieringManager;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, internal_handle_T_Isolate_ptr_72_3c72b};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::HeapObjectIterator;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::debug_objects::{CoverageInfo, DebugInfo};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{ArrayList, TaggedArrayBase_ArrayList_Object_HeapObject};
use crate::src::objects::heap_object::{
    IsFeedbackVector_Tagged_HeapObject, IsJSFunction_Tagged_HeapObject, IsSharedFunctionInfo_Tagged_HeapObject,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::managed::CppGCManaged_Ptr;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::script::{Script, Script_Iterator_, script_type};
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfo_ScriptIterator};
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::utils::PrintF;
use crate::src::wasm::names_provider::NamesProvider;
use crate::src::wasm::string_builder::StringBuilder;
use crate::src::wasm::wasm_code_coverage::{WasmFunctionCoverageData, WasmModuleCoverageData};
use crate::src::wasm::wasm_code_manager::NativeModule;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedToCounterMap {
    pub base: TemplateHashMapImpl_6320,
}

impl rt::Destroy for SharedToCounterMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut SharedToCounterMap) { SharedToCounterMap::dtor(this) }
}

impl SharedToCounterMap {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TemplateHashMapImpl_6320::ctor_u32_T_DefaultAllocationPolicy(
            this as *mut TemplateHashMapImpl_6320,
            kDefaultHashMapCapacity,
            rt::zeroed!(KeyEqualityMatcher<Tagged_Object>),
            rt::zeroed!(DefaultAllocationPolicy),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TemplateHashMapImpl_6320::base_dtor_f6829(this as *mut TemplateHashMapImpl_6320);
    }

    #[inline]
    pub unsafe fn Add(this: *mut Self, key: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>, count: u32) {
        let entry = TemplateHashMapImpl_6320::LookupOrInsert_Lambda_Tagged_SharedFunctionInfo_ref(
            this as *mut TemplateHashMapImpl_6320,
            &raw const key,
            Self::Hash(key),
            &SharedToCounterMap_Add_Lambda { _empty: 0 },
        );
        let old_count = (*entry).value;
        if u32::MAX.wrapping_sub(count) < old_count {
            (*entry).value = u32::MAX;
        } else {
            (*entry).value = old_count.wrapping_add(count);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedToCounterMap_Add_Lambda {
    pub _empty: u8,
}

impl SharedToCounterMap_Add_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> i32 { 0 }
}

impl SharedToCounterMap {
    #[inline]
    pub unsafe fn Get(this: *mut Self, key: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>) -> u32 {
        let entry = TemplateHashMapImpl_6320::Lookup_Tagged_SharedFunctionInfo_ref(
            this as *const TemplateHashMapImpl_6320,
            &raw const key,
            Self::Hash(key),
        );
        if entry.is_null() {
            return 0;
        }
        (*entry).value
    }

    #[inline]
    pub unsafe fn Hash(key: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>) -> u32 {
        key.base.base.ptr() as u32
    }
}

pub unsafe fn StartPosition(info: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>) -> i32 {
    let mut start = SharedFunctionInfo::function_token_position(info.op_arrow());
    if start == kNoSourcePosition {
        start = SharedFunctionInfo::StartPosition(info.op_arrow());
    }
    start
}

pub unsafe fn CompareCoverageBlock(a: CoverageBlock, b: CoverageBlock) -> bool {
    if a.start == b.start {
        return a.end > b.end;
    }
    a.start < b.start
}

pub unsafe fn CompareCoverageBlock_plain(p0: *const CoverageBlock, p1: *const CoverageBlock) -> bool {
    CompareCoverageBlock(*p0, *p1)
}

pub unsafe fn SortBlockData(v: *mut vector_CoverageBlock) {
    // Sort according to the block nesting structure.
    __Cr_sort_T_T_fn_946_1f387::<CoverageBlock>(
        vector_CoverageBlock::begin(v),
        vector_CoverageBlock::end(v),
        Some(CompareCoverageBlock_plain),
    );
}

pub unsafe fn GetSortedBlockData(
    ret: *mut vector_CoverageBlock,
    isolate: *mut Isolate,
    shared: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
) {
    let coverage_info =
        internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<CoverageInfo, Undefined>, CoverageInfo>(
            DebugInfo::coverage_info(SharedFunctionInfo::GetDebugInfo(shared.op_arrow(), isolate).op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
    *ret = vector_CoverageBlock::new();
    let _result = rt::guard(ret);
    if CoverageInfo::slot_count(coverage_info.op_arrow()) == 0 {
        core::mem::forget(_result);
        return;
    }
    let mut i: i32 = 0;
    while i < CoverageInfo::slot_count(coverage_info.op_arrow()) {
        let start_pos = CoverageInfo::slots_start_source_position(coverage_info.op_arrow(), i);
        let until_pos = CoverageInfo::slots_end_source_position(coverage_info.op_arrow(), i);
        let count = CoverageInfo::slots_block_count(coverage_info.op_arrow(), i);
        vector_CoverageBlock::emplace_back_i32_ref_i32_ref_i32_ref(ret, start_pos, until_pos, count);
        i = i.wrapping_add(1);
    }
    SortBlockData(ret);
    core::mem::forget(_result);
}

/// A utility class to simplify logic for performing passes over block coverage
/// ranges. Provides access to the implicit tree structure of ranges (i.e. access
/// to parent and sibling blocks), and supports efficient in-place editing and
/// deletion. The underlying backing store is the array of CoverageBlocks stored
/// on the CoverageFunction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageBlockIterator {
    pub function_: *mut CoverageFunction,
    pub nesting_stack_: vector_CoverageBlock,
    pub ended_: bool,
    pub delete_current_: bool,
    pub read_index_: i32,
    pub write_index_: i32,
}

impl rt::Destroy for CoverageBlockIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut CoverageBlockIterator) { CoverageBlockIterator::dtor(this) }
}

impl CoverageBlockIterator {
    #[inline]
    pub unsafe fn new(function: *mut CoverageFunction) -> Self {
        Self {
            function_: function,
            nesting_stack_: vector_CoverageBlock::new(),
            ended_: false,
            delete_current_: false,
            read_index_: -1,
            write_index_: -1,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::Finalize(this);
        vector_CoverageBlock::__Cr_dtor_6810b(&raw mut (*this).nesting_stack_);
    }

    #[inline]
    pub unsafe fn HasNext(this: *const Self) -> bool {
        (*this).read_index_.wrapping_add(1) < vector_CoverageBlock::size(&raw const (*(*this).function_).blocks) as i32
    }

    #[inline]
    pub unsafe fn Next(this: *mut Self) -> bool {
        if !Self::HasNext(this) {
            if !(*this).ended_ {
                Self::MaybeWriteCurrent(this);
            }
            (*this).ended_ = true;
            return false;
        }
        // If a block has been deleted, subsequent iteration moves trailing blocks
        // to their updated position within the array.
        Self::MaybeWriteCurrent(this);
        if (*this).read_index_ == -1 {
            // Initialize the nesting stack with the function range.
            vector_CoverageBlock::emplace_back_i32_ref_i32_ref_u32_ref_1091(
                &raw mut (*this).nesting_stack_,
                (*(*this).function_).start,
                (*(*this).function_).end,
                (*(*this).function_).count,
            );
        } else if !(*this).delete_current_ {
            vector_CoverageBlock::__Cr_emplace_back_T_1091_2584d(
                &raw mut (*this).nesting_stack_,
                *Self::GetBlock(this),
            );
        }
        (*this).delete_current_ = false;
        (*this).read_index_ = (*this).read_index_.wrapping_add(1);
        let block = Self::GetBlock(this);
        while vector_CoverageBlock::size(&raw const (*this).nesting_stack_) > 1
            && (*vector_CoverageBlock::back(&raw mut (*this).nesting_stack_)).end <= (*block).start
        {
            vector_CoverageBlock::__Cr_pop_back_a6347(&raw mut (*this).nesting_stack_);
        }
        true
    }

    #[inline]
    pub unsafe fn GetBlock(this: *mut Self) -> *mut CoverageBlock {
        vector_CoverageBlock::op_index(&raw mut (*(*this).function_).blocks, (*this).read_index_ as usize)
    }

    #[inline]
    pub unsafe fn GetNextBlock(this: *mut Self) -> *mut CoverageBlock {
        vector_CoverageBlock::op_index(
            &raw mut (*(*this).function_).blocks,
            (*this).read_index_.wrapping_add(1) as usize,
        )
    }

    #[inline]
    pub unsafe fn GetPreviousBlock(this: *mut Self) -> *mut CoverageBlock {
        vector_CoverageBlock::op_index(
            &raw mut (*(*this).function_).blocks,
            (*this).read_index_.wrapping_sub(1) as usize,
        )
    }

    #[inline]
    pub unsafe fn GetParent(this: *mut Self) -> *mut CoverageBlock {
        vector_CoverageBlock::back(&raw mut (*this).nesting_stack_)
    }

    #[inline]
    pub unsafe fn HasSiblingOrChild(this: *mut Self) -> bool {
        Self::HasNext(this) && (*Self::GetNextBlock(this)).start < (*Self::GetParent(this)).end
    }

    #[inline]
    pub unsafe fn GetSiblingOrChild(this: *mut Self) -> *mut CoverageBlock { Self::GetNextBlock(this) }

    /// A range is considered to be at top level if its parent range is the
    /// function range.
    #[inline]
    pub unsafe fn IsTopLevel(this: *const Self) -> bool {
        vector_CoverageBlock::size(&raw const (*this).nesting_stack_) == 1
    }

    #[inline]
    pub unsafe fn DeleteBlock(this: *mut Self) { (*this).delete_current_ = true; }

    #[inline]
    pub unsafe fn MaybeWriteCurrent(this: *mut Self) {
        if (*this).delete_current_ {
            return;
        }
        if (*this).read_index_ >= 0 && (*this).write_index_ != (*this).read_index_ {
            *vector_CoverageBlock::op_index(&raw mut (*(*this).function_).blocks, (*this).write_index_ as usize) =
                *vector_CoverageBlock::op_index(&raw mut (*(*this).function_).blocks, (*this).read_index_ as usize);
        }
        (*this).write_index_ = (*this).write_index_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn Finalize(this: *mut Self) {
        while Self::Next(this) {
            // Just iterate to the end.
        }
        vector_CoverageBlock::__Cr_resize_usize_92f40(
            &raw mut (*(*this).function_).blocks,
            (*this).write_index_ as usize,
        );
    }
}

pub unsafe fn HaveSameSourceRange(lhs: CoverageBlock, rhs: CoverageBlock) -> bool {
    lhs.start == rhs.start && lhs.end == rhs.end
}

pub unsafe fn MergeDuplicateRanges(function: *mut CoverageFunction) {
    let mut iter = CoverageBlockIterator::new(function);
    let _iter = rt::guard(&raw mut iter);
    while CoverageBlockIterator::Next(&raw mut iter) && CoverageBlockIterator::HasNext(&raw const iter) {
        let block = CoverageBlockIterator::GetBlock(&raw mut iter);
        let next_block = CoverageBlockIterator::GetNextBlock(&raw mut iter);
        if !HaveSameSourceRange(*block, *next_block) {
            continue;
        }
        (*next_block).count = (*block).count.max((*next_block).count);
        CoverageBlockIterator::DeleteBlock(&raw mut iter);
    }
}

/// Rewrite position singletons (produced by unconditional control flow
/// like return statements, and by continuation counters) into source
/// ranges that end at the next sibling range or the end of the parent
/// range, whichever comes first.
pub unsafe fn RewritePositionSingletonsToRanges(function: *mut CoverageFunction) {
    let mut iter = CoverageBlockIterator::new(function);
    let _iter = rt::guard(&raw mut iter);
    while CoverageBlockIterator::Next(&raw mut iter) {
        let block = CoverageBlockIterator::GetBlock(&raw mut iter);
        let parent = CoverageBlockIterator::GetParent(&raw mut iter);
        if (*block).start >= (*function).end {
            CoverageBlockIterator::DeleteBlock(&raw mut iter);
        } else if (*block).end == kNoSourcePosition {
            // The current block ends at the next sibling block (if it exists) or the
            // end of the parent block otherwise.
            if CoverageBlockIterator::HasSiblingOrChild(&raw mut iter) {
                (*block).end = (*CoverageBlockIterator::GetSiblingOrChild(&raw mut iter)).start;
            } else if CoverageBlockIterator::IsTopLevel(&raw const iter) {
                // See https://crbug.com/v8/6661. Functions are special-cased because
                // we never want the closing brace to be uncovered. This is mainly to
                // avoid a noisy UI.
                (*block).end = (*parent).end.wrapping_sub(1);
            } else {
                (*block).end = (*parent).end;
            }
        }
    }
}

pub unsafe fn MergeConsecutiveRanges(function: *mut CoverageFunction) {
    let mut iter = CoverageBlockIterator::new(function);
    let _iter = rt::guard(&raw mut iter);
    while CoverageBlockIterator::Next(&raw mut iter) {
        let block = CoverageBlockIterator::GetBlock(&raw mut iter);
        if CoverageBlockIterator::HasSiblingOrChild(&raw mut iter) {
            let sibling = CoverageBlockIterator::GetSiblingOrChild(&raw mut iter);
            if (*sibling).start == (*block).end && (*sibling).count == (*block).count {
                // Best-effort: this pass may miss mergeable siblings in the presence of
                // child blocks.
                (*sibling).start = (*block).start;
                CoverageBlockIterator::DeleteBlock(&raw mut iter);
            }
        }
    }
}

pub unsafe fn MergeNestedRanges(function: *mut CoverageFunction) {
    let mut iter = CoverageBlockIterator::new(function);
    let _iter = rt::guard(&raw mut iter);
    while CoverageBlockIterator::Next(&raw mut iter) {
        let block = CoverageBlockIterator::GetBlock(&raw mut iter);
        let parent = CoverageBlockIterator::GetParent(&raw mut iter);
        if (*parent).count == (*block).count {
            // Transformation may not be valid if sibling blocks exist with a
            // differing count.
            CoverageBlockIterator::DeleteBlock(&raw mut iter);
        }
    }
}

pub unsafe fn RewriteFunctionScopeCounter(function: *mut CoverageFunction) {
    // Every function must have at least the top-level function counter.
    let mut iter = CoverageBlockIterator::new(function);
    let _iter = rt::guard(&raw mut iter);
    if CoverageBlockIterator::Next(&raw mut iter) {
        let block = CoverageBlockIterator::GetBlock(&raw mut iter);
        if (*block).start == SourceRange::kFunctionLiteralSourcePosition
            && (*block).end == SourceRange::kFunctionLiteralSourcePosition
        {
            // If a function-scope block exists, overwrite the function count. It has
            // a more reliable count than what we get from the FeedbackVector (which
            // is imprecise e.g. for generator functions and optimized code).
            (*function).count = (*block).count;
            // Then delete it; for compatibility with non-block coverage modes, the
            // function-scope block is expected in CoverageFunction, not as a
            // CoverageBlock.
            CoverageBlockIterator::DeleteBlock(&raw mut iter);
        }
    }
}

pub unsafe fn FilterAliasedSingletons(function: *mut CoverageFunction) {
    let mut iter = CoverageBlockIterator::new(function);
    let _iter = rt::guard(&raw mut iter);
    CoverageBlockIterator::Next(&raw mut iter); // Advance once since we reference the previous block later.
    while CoverageBlockIterator::Next(&raw mut iter) {
        let previous_block = CoverageBlockIterator::GetPreviousBlock(&raw mut iter);
        let block = CoverageBlockIterator::GetBlock(&raw mut iter);
        let is_singleton = (*block).end == kNoSourcePosition;
        let aliases_start = (*block).start == (*previous_block).start;
        if is_singleton && aliases_start {
            // The previous block must have a full range since duplicate singletons
            // have already been merged.
            // Likewise, the next block must have another start position since
            // singletons are sorted to the end.
            CoverageBlockIterator::DeleteBlock(&raw mut iter);
        }
    }
}

pub unsafe fn FilterUncoveredRanges(function: *mut CoverageFunction) {
    let mut iter = CoverageBlockIterator::new(function);
    let _iter = rt::guard(&raw mut iter);
    while CoverageBlockIterator::Next(&raw mut iter) {
        let block = CoverageBlockIterator::GetBlock(&raw mut iter);
        let parent = CoverageBlockIterator::GetParent(&raw mut iter);
        if (*block).count == 0 && (*parent).count == 0 {
            CoverageBlockIterator::DeleteBlock(&raw mut iter);
        }
    }
}

pub unsafe fn FilterEmptyRanges(function: *mut CoverageFunction) {
    let mut iter = CoverageBlockIterator::new(function);
    let _iter = rt::guard(&raw mut iter);
    while CoverageBlockIterator::Next(&raw mut iter) {
        let block = CoverageBlockIterator::GetBlock(&raw mut iter);
        if (*block).start == (*block).end {
            CoverageBlockIterator::DeleteBlock(&raw mut iter);
        }
    }
}

pub unsafe fn ClampToBinary(function: *mut CoverageFunction) {
    let mut iter = CoverageBlockIterator::new(function);
    let _iter = rt::guard(&raw mut iter);
    while CoverageBlockIterator::Next(&raw mut iter) {
        let block = CoverageBlockIterator::GetBlock(&raw mut iter);
        if (*block).count > 0 {
            (*block).count = 1;
        }
    }
}

pub unsafe fn ResetAllBlockCounts(
    isolate: *mut Isolate,
    shared: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
) {
    let coverage_info =
        internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<CoverageInfo, Undefined>, CoverageInfo>(
            DebugInfo::coverage_info(SharedFunctionInfo::GetDebugInfo(shared.op_arrow(), isolate).op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
    let mut i: i32 = 0;
    while i < CoverageInfo::slot_count(coverage_info.op_arrow()) {
        CoverageInfo::ResetBlockCount(coverage_info.op_arrow(), i);
        i = i.wrapping_add(1);
    }
}

pub unsafe fn IsBlockMode(mode: CoverageMode) -> bool {
    match mode {
        coverage_mode::kBlockBinary | coverage_mode::kBlockCount => true,
        _ => false,
    }
}

pub unsafe fn IsBinaryMode(mode: CoverageMode) -> bool {
    match mode {
        coverage_mode::kBlockBinary | coverage_mode::kPreciseBinary => true,
        _ => false,
    }
}

pub unsafe fn CollectBlockCoverageInternal(
    isolate: *mut Isolate,
    function: *mut CoverageFunction,
    info: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    mode: CoverageMode,
) {
    // Functions with empty source ranges are not interesting to report. This can
    // happen e.g. for internally-generated functions like class constructors.
    if !CoverageFunction::HasNonEmptySourceRange(function) {
        return;
    }
    (*function).has_block_coverage = true;
    {
        rt::temp!(t_1, vector_CoverageBlock);
        GetSortedBlockData(t_1.p(), isolate, info);
        vector_CoverageBlock::__Cr_op_assign_T_3184f(&raw mut (*function).blocks, t_1.live());
    }
    // If in binary mode, only report counts of 0/1.
    if mode == coverage_mode::kBlockBinary {
        ClampToBinary(function);
    }
    // To stay compatible with non-block coverage modes, the function-scope count
    // is expected to be in the CoverageFunction, not as part of its blocks.
    // This finds the function-scope counter, overwrites CoverageFunction::count,
    // and removes it from the block list.
    //
    // Important: Must be called before other transformation passes.
    RewriteFunctionScopeCounter(function);
    // Functions without blocks don't need to be processed further.
    if !CoverageFunction::HasBlocks(function) {
        return;
    }
    // Remove singleton ranges with the same start position as a full range and
    // throw away their counts.
    // Singleton ranges are only intended to split existing full ranges and should
    // never expand into a full range. Consider 'if (cond) { ... } else { ... }'
    // as a problematic example; if the then-block produces a continuation
    // singleton, it would incorrectly expand into the else range.
    // For more context, see https://crbug.com/v8/8237.
    FilterAliasedSingletons(function);
    // Rewrite all singletons (created e.g. by continuations and unconditional
    // control flow) to ranges.
    RewritePositionSingletonsToRanges(function);
    // Merge nested and consecutive ranges with identical counts.
    // Note that it's necessary to merge duplicate ranges prior to merging nested
    // changes in order to avoid invalid transformations. See crbug.com/827530.
    MergeConsecutiveRanges(function);
    SortBlockData(&raw mut (*function).blocks);
    MergeDuplicateRanges(function);
    MergeNestedRanges(function);
    MergeConsecutiveRanges(function);
    // Filter out ranges with count == 0 unless the immediate parent range has
    // a count != 0.
    FilterUncoveredRanges(function);
    // Filter out ranges of zero length.
    FilterEmptyRanges(function);
}

pub unsafe fn CollectBlockCoverage(
    isolate: *mut Isolate,
    function: *mut CoverageFunction,
    info: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    mode: CoverageMode,
) {
    CollectBlockCoverageInternal(isolate, function, info, mode);
    // Reset all counters on the DebugInfo to zero.
    ResetAllBlockCounts(isolate, info);
}

pub unsafe fn PrintBlockCoverage(
    function: *const CoverageFunction,
    info: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    has_nonempty_source_range: bool,
    function_is_relevant: bool,
) {
    let mut function_name =
        String_::ToCString((*function).name.internal_op_arrow_const_e867b().op_arrow(), std::ptr::null_mut::<usize>());
    let _function_name = rt::guard(&raw mut function_name);
    PrintF(
        c"Coverage for function='%s', SFI=%p, has_nonempty_source_range=%d, function_is_relevant=%d\n".as_ptr(),
        rt::va!(
            function_name.get(),
            info.base.base.ptr() as *mut rt::c_void,
            has_nonempty_source_range as i32,
            function_is_relevant as i32
        ),
    );
    PrintF(
        c"{start: %d, end: %d, count: %d}\n".as_ptr(),
        rt::va!((*function).start, (*function).end, (*function).count),
    );
    for block in rt::each(
        vector_CoverageBlock::begin_const(&raw const (*function).blocks).__i_,
        vector_CoverageBlock::end_const(&raw const (*function).blocks).__i_,
    ) {
        PrintF(c"{start: %d, end: %d, count: %d}\n".as_ptr(), rt::va!((*block).start, (*block).end, (*block).count));
    }
}

pub unsafe fn CollectAndMaybeResetCounts(
    isolate: *mut Isolate,
    counter_map: *mut SharedToCounterMap,
    coverage_mode: CoverageMode,
) {
    let reset_count = coverage_mode != coverage_mode::kBestEffort;
    match Isolate::code_coverage_mode(isolate) {
        coverage_mode::kBlockBinary
        | coverage_mode::kBlockCount
        | coverage_mode::kPreciseBinary
        | coverage_mode::kPreciseCount => {
            // Feedback vectors are already listed to prevent losing them to GC.
            let list = internal_Cast_T_SourceLocation_520_d4b93::<Object, ArrayList>(
                Factory::feedback_vectors_for_profiling_tools(Isolate::factory(isolate)),
                SourceLocation::CurrentIfDebug(),
            );
            let list_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut ArrayList::ulength(
                list.internal_op_arrow_const_e867b().op_arrow(),
            ));
            for i in 0..list_len {
                let vector = internal_Cast_Tagged_Object_SourceLocation_520_19179::<FeedbackVector>(
                    TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                        list.internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
                let shared = FeedbackVector::shared_function_info(vector.op_arrow());
                let mut count = FeedbackVector::invocation_count(vector.op_arrow()) as u32;
                if reset_count {
                    FeedbackVector::clear_invocation_count(vector.op_arrow(), kRelaxedStore);
                }
                SharedToCounterMap::Add(counter_map, shared, count);
            }
        }
        coverage_mode::kBestEffort => {
            rt::local!(heap_iterator, HeapObjectIterator);
            HeapObjectIterator::ctor(heap_iterator, Isolate::heap(isolate), HeapObjectIterator::kNoFiltering);
            let _heap_iterator = rt::guard(heap_iterator);
            let mut current_obj = HeapObjectIterator::Next(heap_iterator);
            while !current_obj.is_null() {
                'next: {
                    if !IsJSFunction_Tagged_HeapObject(current_obj) {
                        break 'next;
                    }
                    let func = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSFunction>(
                        current_obj,
                        SourceLocation::CurrentIfDebug(),
                    );
                    let shared = JSFunction::shared(func.op_arrow());
                    if !SharedFunctionInfo::IsSubjectToDebugging(shared.op_arrow()) {
                        break 'next;
                    }
                    if !(JSFunction::has_feedback_vector(func.op_arrow())
                        || JSFunction::has_closure_feedback_cell_array(func.op_arrow()))
                    {
                        break 'next;
                    }
                    let mut count: u32 = 0;
                    if JSFunction::has_feedback_vector(func.op_arrow()) {
                        count =
                            FeedbackVector::invocation_count(JSFunction::feedback_vector(func.op_arrow()).op_arrow())
                                as u32;
                    } else if SharedFunctionInfo::HasBytecodeArray(JSFunction::shared(func.op_arrow()).op_arrow())
                        && FeedbackCell::interrupt_budget(JSFunction::raw_feedback_cell(func.op_arrow()).op_arrow())
                            < TieringManager::InterruptBudgetFor(
                                isolate,
                                func,
                                __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
                            )
                    {
                        // We haven't allocated feedback vector, but executed the function
                        // atleast once. We don't have precise invocation count here.
                        count = 1;
                    }
                    SharedToCounterMap::Add(counter_map, shared, count);
                }
                current_obj = HeapObjectIterator::Next(heap_iterator);
            }
            // Also check functions on the stack to collect the count map. With lazy
            // feedback allocation we may miss counting functions if the feedback
            // vector wasn't allocated yet and the function's interrupt budget wasn't
            // updated (i.e. it didn't execute return / jump).
            {
                rt::local!(it, JavaScriptStackFrameIterator);
                JavaScriptStackFrameIterator::ctor(it, isolate);
                while !JavaScriptStackFrameIterator::done(it) {
                    'next: {
                        let this_1 = JavaScriptStackFrameIterator::frame(it) as *const JavaScriptFrame;
                        let shared = JSFunction::shared(JavaScriptFrame::function(this_1).op_arrow());
                        if SharedToCounterMap::Get(counter_map, shared) != 0 {
                            break 'next;
                        }
                        SharedToCounterMap::Add(counter_map, shared, 1);
                    }
                    JavaScriptStackFrameIterator::Advance(it);
                }
            }
        }
        _ => {}
    }
}

/// A {SFI, count} tuple is used to sort by source range (stored on
/// the SFI) and call count (in the counter map).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfoAndCount {
    pub info: Handle<SharedFunctionInfo>,
    pub count: u32,
    pub start: i32,
    pub end: i32,
}

impl SharedFunctionInfoAndCount {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).info = (*p1).info;
        (*this).count = (*p1).count;
        (*this).start = (*p1).start;
        (*this).end = (*p1).end;
        this
    }

    #[inline]
    pub unsafe fn new(info: Handle<SharedFunctionInfo>, count: u32) -> Self {
        Self {
            info,
            count,
            start: StartPosition(info.internal_op_deref_const_a21ff()),
            end: SharedFunctionInfo::EndPosition(info.internal_op_arrow_const_e867b().op_arrow()),
        }
    }

    /// Sort by:
    /// - start, ascending.
    /// - end, descending.
    /// - info.is_toplevel() first
    /// - count, descending.
    #[inline]
    pub unsafe fn op_lt(this: *const Self, that: *const Self) -> bool {
        if (*this).start != (*that).start {
            return (*this).start < (*that).start;
        }
        if (*this).end != (*that).end {
            return (*this).end > (*that).end;
        }
        if SharedFunctionInfo::is_toplevel((*this).info.internal_op_arrow_const_e867b().op_arrow())
            != SharedFunctionInfo::is_toplevel((*that).info.internal_op_arrow_const_e867b().op_arrow())
        {
            return SharedFunctionInfo::is_toplevel((*this).info.internal_op_arrow_const_e867b().op_arrow());
        }
        (*this).count > (*that).count
    }
}

impl Coverage {
    /// Collecting precise coverage only works if the modes kPreciseCount or
    /// kPreciseBinary is selected. The invocation count is reset on collection.
    /// In case of kPreciseCount, an updated count since last collection is
    /// returned. In case of kPreciseBinary, a count of 1 is returned if a
    /// function has been executed for the first time since last collection.
    pub unsafe fn CollectPrecise(isolate: *mut Isolate) -> unique_ptr_Coverage {
        let mut result = Self::Collect(isolate, Isolate::code_coverage_mode(isolate));
        let _result = rt::guard(&raw mut result);
        if Isolate::is_precise_binary_code_coverage(isolate) || Isolate::is_block_binary_code_coverage(isolate) {
            // We do not have to hold onto feedback vectors for invocations we already
            // reported. So we can reset the list.
            Isolate::SetFeedbackVectorsForProfilingTools(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).empty_array_list().base.base.base,
                ),
            );
        }
        core::mem::forget(_result);
        result
    }

    /// Collecting best effort coverage always works, but may be imprecise
    /// depending on selected mode. The invocation count is not reset.
    pub unsafe fn CollectBestEffort(isolate: *mut Isolate) -> unique_ptr_Coverage {
        Self::Collect(isolate, coverage_mode::kBestEffort)
    }

    pub unsafe fn CollectWasmData(isolate: *mut Isolate) -> unique_ptr_Coverage {
        // Unsupported if jitless mode is enabled at build-time since related
        // optimizations deactivate invocation count updates.
        // Iterate shared function infos of every script and build a mapping
        // between source ranges and invocation counts.
        let mut result =
            unique_ptr_Coverage::new_165(rt::new_at(rt::operator_new(size_of::<Self>()) as *mut Self, Self::new()));
        let _result = rt::guard(&raw mut result);
        // We cannot allocate inside the iterator, so we temporarily store function
        // names as std::strings in this vector.
        let mut function_names = vector_string::new();
        let _function_names = rt::guard(&raw mut function_names);
        {
            rt::local!(script_it, Script_Iterator_);
            Script_Iterator_::ctor(script_it, isolate);
            let mut script = Script_Iterator_::Next(script_it);
            while !script.base.is_null() {
                'next: {
                    if Script::type_(script.op_arrow()) != script_type::kWasm {
                        break 'next;
                    }
                    // Create and add new script data.
                    vector_CoverageScript::emplace_back_Handle_Script_ref(
                        result.op_arrow() as *mut vector_CoverageScript,
                        &mut internal_handle_T_Isolate_ptr_72_3c72b::<Script>(script, isolate),
                    );
                    let functions =
                        &raw mut (*vector_CoverageScript::back(result.op_arrow() as *mut vector_CoverageScript))
                            .functions;
                    let mut native_module = Script::wasm_native_module(script.op_arrow());
                    let _native_module = rt::guard(&raw mut native_module);
                    let wasm_module =
                        NativeModule::module(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module));
                    let coverage_data = (*NativeModule::coverage_data(CppGCManaged_Ptr::<NativeModule>::op_arrow(
                        &raw mut native_module,
                    )))
                    .get() as *const WasmModuleCoverageData;
                    let mut declared_function_index: i32 = 0;
                    while declared_function_index < WasmModuleCoverageData::function_count(coverage_data) as i32 {
                        {
                            let function_index =
                                declared_function_index.wrapping_add((*wasm_module).num_imported_functions as i32);
                            rt::local!(sb, StringBuilder);
                            StringBuilder::ctor(sb);
                            let _sb = rt::guard(sb);
                            rt::local!(names_provider, NamesProvider);
                            NamesProvider::ctor(
                                names_provider,
                                wasm_module,
                                NativeModule::wire_bytes(CppGCManaged_Ptr::<NativeModule>::op_arrow(
                                    &raw mut native_module,
                                )),
                            );
                            let _names_provider = rt::guard(names_provider);
                            NamesProvider::PrintFunctionName(
                                names_provider,
                                sb,
                                function_index as u32,
                                NamesProvider::kDevTools,
                                NamesProvider::kDontPrintIndex,
                            );
                            vector_string::__Cr_emplace_back_const_i8_ptr_usize_i8_ptr_ref_usize_ref_1091_8ae9f(
                                &raw mut function_names,
                                &mut StringBuilder::start(sb),
                                &mut StringBuilder::length(sb),
                            );
                            let mut function = CoverageFunction::new_i32(
                                0,
                                0,
                                0,
                                Handle::<String_>::new_T_172::<InternalizedString>(
                                    FactoryBase::<Factory>::internal_empty_string_2ea47(
                                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                                    ),
                                ),
                            );
                            let _function = rt::guard(&raw mut function);
                            let function_coverage = WasmModuleCoverageData::GetFunctionCoverageData(
                                coverage_data,
                                declared_function_index as usize,
                            ) as *const WasmFunctionCoverageData;
                            if !function_coverage.is_null() {
                                let code_ranges = WasmFunctionCoverageData::code_ranges(function_coverage);
                                for i_code_range in 0..code_ranges.size() {
                                    let code_range = *code_ranges.op_index(i_code_range);
                                    let counters = WasmFunctionCoverageData::counters(function_coverage);
                                    vector_CoverageBlock::emplace_back_i32_ref_i32_ref_u32_ref_1091(
                                        &raw mut function.blocks,
                                        code_range.start,
                                        code_range.end,
                                        *counters.op_index(i_code_range),
                                    );
                                }
                            }
                            vector_CoverageFunction::emplace_back_CoverageFunction_ref(functions, &raw mut function);
                        }
                        declared_function_index = declared_function_index.wrapping_add(1);
                    }
                    // Remove entries for scripts that have no coverage.
                    if vector_CoverageFunction::empty(functions) {
                        vector_CoverageScript::__Cr_pop_back_5c2c1(result.op_arrow() as *mut vector_CoverageScript);
                    }
                }
                script = Script_Iterator_::Next(script_it);
            }
        }
        let mut i_name: usize = 0;
        let range_1 = result.op_deref();
        for script in rt::each(
            vector_CoverageScript::begin(range_1 as *mut vector_CoverageScript).__i_,
            vector_CoverageScript::end(range_1 as *mut vector_CoverageScript).__i_,
        ) {
            for function in rt::each(
                vector_CoverageFunction::begin(&raw mut (*script).functions).__i_,
                vector_CoverageFunction::end(&raw mut (*script).functions).__i_,
            ) {
                (*function).name = Factory::InternalizeUtf8String(
                    Isolate::factory(isolate),
                    string::to_string_view(vector_string::op_index(&raw mut function_names, i_name)),
                );
                i_name = i_name.wrapping_add(1);
            }
        }
        core::mem::forget(_result);
        result
    }

    pub unsafe fn Collect(isolate: *mut Isolate, collection_mode: CoverageMode) -> unique_ptr_Coverage {
        // Unsupported if jitless mode is enabled at build-time since related
        // optimizations deactivate invocation count updates.
        // Collect call counts for all functions.
        rt::local!(counter_map, SharedToCounterMap);
        SharedToCounterMap::ctor(counter_map);
        let _counter_map = rt::guard(counter_map);
        CollectAndMaybeResetCounts(isolate, counter_map, collection_mode);
        // Iterate shared function infos of every script and build a mapping
        // between source ranges and invocation counts.
        let mut result =
            unique_ptr_Coverage::new_165(rt::new_at(rt::operator_new(size_of::<Self>()) as *mut Self, Self::new()));
        let _result = rt::guard(&raw mut result);
        let mut scripts = vector_Handle_Script::new();
        let _scripts = rt::guard(&raw mut scripts);
        rt::local!(script_it, Script_Iterator_);
        Script_Iterator_::ctor(script_it, isolate);
        let mut script = Script_Iterator_::Next(script_it);
        while !script.base.is_null() {
            if Script::IsUserJavaScript(script.op_arrow()) {
                vector_Handle_Script::__Cr_push_back_T_780bf(
                    &raw mut scripts,
                    internal_handle_T_Isolate_ptr_72_3c72b::<Script>(script, isolate),
                );
            }
            script = Script_Iterator_::Next(script_it);
        }
        for mut script in rt::values(
            vector_Handle_Script::begin(&raw mut scripts).__i_,
            vector_Handle_Script::end(&raw mut scripts).__i_,
        ) {
            // Create and add new script data.
            vector_CoverageScript::emplace_back_Handle_Script_ref(
                result.op_arrow() as *mut vector_CoverageScript,
                &raw mut script,
            );
            let functions =
                &raw mut (*vector_CoverageScript::back(result.op_arrow() as *mut vector_CoverageScript)).functions;
            let mut sorted = vector_SharedFunctionInfoAndCount::new();
            let _sorted = rt::guard(&raw mut sorted);
            {
                // Sort functions by start position, from outer to inner functions.
                rt::local!(infos, SharedFunctionInfo_ScriptIterator);
                SharedFunctionInfo_ScriptIterator::ctor_Isolate_ptr(
                    infos,
                    isolate,
                    script.internal_op_deref_const_a21ff(),
                );
                let mut info = SharedFunctionInfo_ScriptIterator::Next(infos);
                while !info.base.is_null() {
                    vector_SharedFunctionInfoAndCount::emplace_back_Handle_SharedFunctionInfo_u32(
                        &raw mut sorted,
                        internal_handle_T_Isolate_ptr_72_3c72b::<SharedFunctionInfo>(info, isolate),
                        SharedToCounterMap::Get(counter_map, info),
                    );
                    info = SharedFunctionInfo_ScriptIterator::Next(infos);
                }
                sort_bcb0(
                    vector_SharedFunctionInfoAndCount::begin(&raw mut sorted),
                    vector_SharedFunctionInfoAndCount::end(&raw mut sorted),
                );
            }
            // Stack to track nested functions, referring function by index.
            let mut nesting = vector_ElementOfImplCorpusType::new();
            let _nesting = rt::guard(&raw mut nesting);
            // Use sorted list to reconstruct function nesting.
            for v in rt::each(
                vector_SharedFunctionInfoAndCount::begin(&raw mut sorted).__i_,
                vector_SharedFunctionInfoAndCount::end(&raw mut sorted).__i_,
            ) {
                let mut info = DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef((*v).info);
                let start = (*v).start;
                let end = (*v).end;
                let mut count = (*v).count;
                // Find the correct outer function based on start position.
                //
                // This is, in general, not robust when considering two functions with
                // identical source ranges; then the notion of inner and outer is unclear.
                // Identical source ranges arise when the source range of top-most entity
                // (e.g. function) in the script is identical to the whole script, e.g.
                // <script>function foo() {}<script>. The script has its own shared
                // function info, which has the same source range as the SFI for `foo`.
                // Node.js creates an additional wrapper for scripts (again with identical
                // source range) and those wrappers will have a call count of zero even if
                // the wrapped script was executed (see v8:9212). We mitigate this issue
                // by sorting top-level SFIs first among SFIs with the same source range:
                // This ensures top-level SFIs are processed first. If a top-level SFI has
                // a non-zero call count, it gets recorded due to `function_is_relevant`
                // below (e.g. script wrappers), while top-level SFIs with zero call count
                // do not get reported (this ensures node's extra wrappers do not get
                // reported). If two SFIs with identical source ranges get reported, we
                // report them in decreasing order of call count, as in all known cases
                // this corresponds to the nesting order. In the case of the script tag
                // example above, we report the zero call count of `foo` last. As it turns
                // out, embedders started to rely on functions being reported in nesting
                // order.
                // TODO(jgruber):  Investigate whether it is possible to remove node's
                // extra  top-level wrapper script, or change its source range, or ensure
                // that it follows the invariant that nesting order is descending count
                // order for SFIs with identical source ranges.
                while !vector_ElementOfImplCorpusType::empty(&raw const nesting)
                    && (*vector_CoverageFunction::__Cr_at_usize_ca7ed(
                        functions,
                        *vector_ElementOfImplCorpusType::back(&raw mut nesting),
                    ))
                    .end <= start
                {
                    vector_ElementOfImplCorpusType::__Cr_pop_back_a6347(&raw mut nesting);
                }
                if count != 0 {
                    match collection_mode {
                        coverage_mode::kBlockCount | coverage_mode::kPreciseCount => {}
                        coverage_mode::kBlockBinary | coverage_mode::kPreciseBinary => {
                            count = if SharedFunctionInfo::has_reported_binary_coverage(
                                info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            ) {
                                0i32
                            } else {
                                1i32
                            } as u32;
                            SharedFunctionInfo::set_has_reported_binary_coverage(
                                info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                true,
                            );
                        }
                        coverage_mode::kBestEffort => {
                            count = 1;
                        }
                        _ => {}
                    }
                }
                let name = SharedFunctionInfo::DebugName(
                    isolate,
                    info,
                    StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true),
                );
                let mut function = CoverageFunction::new_i32(start, end, count, name);
                let _function = rt::guard(&raw mut function);
                if IsBlockMode(collection_mode)
                    && SharedFunctionInfo::HasCoverageInfo(
                        info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        isolate,
                    )
                {
                    CollectBlockCoverage(
                        isolate,
                        &raw mut function,
                        info.internal_op_deref_const_6bcd5(),
                        collection_mode,
                    );
                }
                // Only include a function range if itself or its parent function is
                // covered, or if it contains non-trivial block coverage.
                let is_covered = count != 0;
                let parent_is_covered = !vector_ElementOfImplCorpusType::empty(&raw const nesting)
                    && (*vector_CoverageFunction::__Cr_at_usize_ca7ed(
                        functions,
                        *vector_ElementOfImplCorpusType::back(&raw mut nesting),
                    ))
                    .count
                        != 0;
                let has_block_coverage = !vector_CoverageBlock::empty(&raw const function.blocks);
                let function_is_relevant = is_covered || parent_is_covered || has_block_coverage;
                // It must also have a non-empty source range (otherwise it is not
                // interesting to report).
                let has_nonempty_source_range = CoverageFunction::HasNonEmptySourceRange(&raw const function);
                if has_nonempty_source_range && function_is_relevant {
                    vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dc848(
                        &raw mut nesting,
                        vector_CoverageFunction::size(functions),
                    );
                    vector_CoverageFunction::emplace_back_CoverageFunction_ref(functions, &raw mut function);
                }
                if (*v8_flags.p()).trace_block_coverage.to_bool() {
                    PrintBlockCoverage(
                        &raw const function,
                        info.internal_op_deref_const_6bcd5(),
                        has_nonempty_source_range,
                        function_is_relevant,
                    );
                }
            }
            // Remove entries for scripts that have no coverage.
            if vector_CoverageFunction::empty(functions) {
                vector_CoverageScript::__Cr_pop_back_5c2c1(result.op_arrow() as *mut vector_CoverageScript);
            }
        }
        core::mem::forget(_result);
        result
    }

    pub unsafe fn SelectMode(isolate: *mut Isolate, mode: CoverageMode) {
        if mode != Isolate::code_coverage_mode(isolate) {
            // Changing the coverage mode can change the bytecode that would be
            // generated for a function, which can interfere with lazy source positions,
            // so just force source position collection whenever there's such a change.
            Isolate::CollectSourcePositionsForAllBytecodeArrays(isolate);
            // Changing the coverage mode changes the generated bytecode and hence it is
            // not safe to flush bytecode. Set a flag here, so we can disable bytecode
            // flushing.
            Isolate::set_disable_bytecode_flushing(isolate, true);
        }
        match mode {
            coverage_mode::kBestEffort => {
                // Note that DevTools switches back to best-effort coverage once the
                // recording is stopped. Since we delete coverage infos at that point, any
                // following coverage recording (without reloads) will be at function
                // granularity.
                Debug::RemoveAllCoverageInfos(Isolate::debug(isolate));
                Isolate::SetFeedbackVectorsForProfilingTools(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
                    ),
                );
            }
            coverage_mode::kBlockBinary
            | coverage_mode::kBlockCount
            | coverage_mode::kPreciseBinary
            | coverage_mode::kPreciseCount => {
                let _scope = rt::scoped(HandleScope::new(isolate));
                // Remove all optimized function. Optimized and inlined functions do not
                // increment invocation count.
                Deoptimizer::DeoptimizeAll(isolate);
                let mut funcs_needing_feedback_vector = vector_Handle_JSFunction::new();
                let _funcs_needing_feedback_vector = rt::guard(&raw mut funcs_needing_feedback_vector);
                {
                    rt::local!(heap_iterator, HeapObjectIterator);
                    HeapObjectIterator::ctor(heap_iterator, Isolate::heap(isolate), HeapObjectIterator::kNoFiltering);
                    let _heap_iterator = rt::guard(heap_iterator);
                    let mut o = HeapObjectIterator::Next(heap_iterator);
                    while !o.is_null() {
                        if IsJSFunction_Tagged_HeapObject(o) {
                            let func = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSFunction>(
                                o,
                                SourceLocation::CurrentIfDebug(),
                            );
                            if JSFunction::has_closure_feedback_cell_array(func.op_arrow()) {
                                vector_Handle_JSFunction::__Cr_push_back_T_780bf(
                                    &raw mut funcs_needing_feedback_vector,
                                    Handle::<JSFunction>::internal_new_T_Isolate_ptr_8d6f3(func, isolate),
                                );
                            }
                        } else if IsBinaryMode(mode) && IsSharedFunctionInfo_Tagged_HeapObject(o) {
                            // If collecting binary coverage, reset
                            // SFI::has_reported_binary_coverage to avoid optimizing / inlining
                            // functions before they have reported coverage.
                            let shared = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SharedFunctionInfo>(
                                o,
                                SourceLocation::CurrentIfDebug(),
                            );
                            SharedFunctionInfo::set_has_reported_binary_coverage(shared.op_arrow(), false);
                        } else if IsFeedbackVector_Tagged_HeapObject(o) {
                            // In any case, clear any collected invocation counts.
                            FeedbackVector::clear_invocation_count(
                                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FeedbackVector>(
                                    o,
                                    SourceLocation::CurrentIfDebug(),
                                )
                                .op_arrow(),
                                kRelaxedStore,
                            );
                        }
                        o = HeapObjectIterator::Next(heap_iterator);
                    }
                }
                let mut begin_1 = vector_Handle_JSFunction::begin(&raw mut funcs_needing_feedback_vector);
                let end_1 = vector_Handle_JSFunction::end(&raw mut funcs_needing_feedback_vector);
                while !__Cr_op_eq_T_T_bc68b::<Handle<JSFunction>>(begin_1, end_1) {
                    let func = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(*begin_1.op_deref());
                    let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_Isolate(
                        JSFunction::shared(func.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                        isolate,
                    );
                    rt::check!(is_compiled_scope.is_compiled(), V8_Fatal, c"is_compiled_scope.is_compiled()");
                    JSFunction::EnsureFeedbackVector(isolate, func, &raw mut is_compiled_scope);
                    __wrap_iter::<*mut Handle<JSFunction>>::__Cr_op_inc_0be8d(&raw mut begin_1);
                }
                // Root all feedback vectors to avoid early collection.
                Isolate::MaybeInitializeVectorListFromHeap(isolate);
            }
            _ => {}
        }
        Isolate::set_code_coverage_mode(isolate, mode);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageBlock {
    pub start: i32,
    pub end: i32,
    pub count: u32,
}

impl CoverageBlock {
    #[inline]
    pub unsafe fn new_i32(s: i32, e: i32, c: u32) -> Self { Self { start: s, end: e, count: c } }

    #[inline]
    pub unsafe fn new() -> Self { Self::new_i32(kNoSourcePosition, kNoSourcePosition, 0) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageFunction {
    pub start: i32,
    pub end: i32,
    pub count: u32,
    pub name: Handle<String_>,
    /// Blocks are sorted by start position, from outer to inner blocks.
    pub blocks: vector_CoverageBlock,
    pub has_block_coverage: bool,
}

impl rt::Destroy for CoverageFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut CoverageFunction) { CoverageFunction::dtor(this) }
}

impl CoverageFunction {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            start: (*p1).start,
            end: (*p1).end,
            count: (*p1).count,
            name: (*p1).name,
            blocks: vector_CoverageBlock::__Cr_new_T_8c437(&raw mut (*p1).blocks),
            has_block_coverage: (*p1).has_block_coverage,
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        (*this).start = (*p1).start;
        (*this).end = (*p1).end;
        (*this).count = (*p1).count;
        (*this).name = (*p1).name;
        vector_CoverageBlock::__Cr_ctor_T_b7b0f(&raw mut (*this).blocks, &raw const (*p1).blocks);
        (*this).has_block_coverage = (*p1).has_block_coverage;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_CoverageBlock::__Cr_dtor_6810b(&raw mut (*this).blocks); }

    #[inline]
    pub unsafe fn new_i32(s: i32, e: i32, c: u32, n: Handle<String_>) -> Self {
        Self { start: s, end: e, count: c, name: n, blocks: vector_CoverageBlock::new(), has_block_coverage: false }
    }

    #[inline]
    pub unsafe fn HasNonEmptySourceRange(this: *const Self) -> bool {
        (*this).start < (*this).end && (*this).start >= 0
    }

    #[inline]
    pub unsafe fn HasBlocks(this: *const Self) -> bool { !vector_CoverageBlock::empty(&raw const (*this).blocks) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageScript {
    pub script: Handle<Script>,
    /// Functions are sorted by start position, from outer to inner function.
    pub functions: vector_CoverageFunction,
}

impl CoverageScript {
    #[inline]
    pub unsafe fn new_CoverageScript_ref(p1: *mut Self) -> Self {
        Self { script: (*p1).script, functions: vector_CoverageFunction::__Cr_new_T_8c437(&raw mut (*p1).functions) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_CoverageFunction::__Cr_dtor_02ebe(&raw mut (*this).functions); }

    /// Initialize top-level function in case it has been garbage-collected.
    #[inline]
    pub unsafe fn new(s: Handle<Script>) -> Self { Self { script: s, functions: vector_CoverageFunction::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Coverage {
    pub base: vector_CoverageScript,
}

impl Coverage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_CoverageScript::__Cr_dtor_23266(this as *mut vector_CoverageScript); }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: vector_CoverageScript::new() } }
}
