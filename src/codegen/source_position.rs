// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/source-position.cc, src/codegen/source-position.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::bit_field::{
    BitField_bool_0_1_usize, BitField_i32_1_20_usize, BitField_i32_1_30_usize, BitField_i32_21_10_usize,
    BitField_i32_31_16_usize,
};
use crate::src::codegen::optimized_compilation_info::{
    OptimizedCompilationInfo, OptimizedCompilationInfo_InlinedFunctionHolder,
};
use crate::src::common::globals::kNoSourcePosition;
use crate::src::copies::lib::__vector::vector::{vector_InlinedFunctionHolder, vector_SourcePositionInfo};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_Script, DirectHandle_SharedFunctionInfo, Handle_DeoptimizationData, Handle_Script,
    Handle_SharedFunctionInfo, handle_Script, indirect_handle_SharedFunctionInfo,
};
use crate::src::objects::casting::{Cast_Script_HeapObject_Tagged, Cast_Script_Object_Tagged, Cast_String__Object_Tagged};
use crate::src::objects::code::Code;
use crate::src::objects::deoptimization_data::DeoptimizationData;
use crate::src::objects::heap_object::{IsScript, IsScript_Tagged_HeapObject, IsString};
use crate::src::objects::pod_array::PodArrayBase_InliningPosition_9040;
use crate::src::objects::script::{Script, Script_PositionInfo, script_offset_flag};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_Code, Tagged_Object, Tagged_SharedFunctionInfo};

pub unsafe fn op_shl_SourcePositionInfo_ref(out: *mut ostream, pos: *const SourcePositionInfo) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(out, c"<".as_ptr());
    if !(*pos).script.base.is_null() && IsString(Script::name((*pos).script.op_arrow().op_arrow())) {
        op_shl_char_traits_i8_i8_ptr(
            out,
            rt::scoped(String_::ToCString(
                Cast_String__Object_Tagged(
                    Script::name((*pos).script.op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                std::ptr::null_mut::<usize>(),
            ))
            .0
            .get(),
        );
    } else {
        op_shl_char_traits_i8_i8_ptr(out, c"unknown".as_ptr());
    }
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(out, c":".as_ptr()), (*pos).line.wrapping_add(1)),
                c":".as_ptr(),
            ),
            (*pos).column.wrapping_add(1),
        ),
        c">".as_ptr(),
    );
    out
}

pub unsafe fn op_shl_vector_SourcePositionInfo_ref(
    out: *mut ostream,
    stack: *const vector_SourcePositionInfo,
) -> *mut ostream {
    let mut first: bool = true;
    for pos in
        rt::each(vector_SourcePositionInfo::begin_const(stack).__i_, vector_SourcePositionInfo::end_const(stack).__i_)
    {
        if !first {
            op_shl_char_traits_i8_i8_ptr(out, c" inlined at ".as_ptr());
        }
        op_shl_SourcePositionInfo_ref(out, pos);
        first = false;
    }
    out
}

pub unsafe fn op_shl(out: *mut ostream, pos: *const SourcePosition) -> *mut ostream {
    if (*pos).isInlined() {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(out, c"<inlined(".as_ptr()), (*pos).InliningId()),
            c"):".as_ptr(),
        );
    } else {
        op_shl_char_traits_i8_i8_ptr(out, c"<not inlined:".as_ptr());
    }
    if (*pos).IsExternal() {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(ostream::op_shl_i32(out, (*pos).ExternalLine()), c", ".as_ptr()),
                (*pos).ExternalFileId(),
            ),
            c">".as_ptr(),
        );
    } else {
        op_shl_char_traits_i8_i8_ptr(ostream::op_shl_i32(out, (*pos).ScriptOffset()), c">".as_ptr());
    }
    out
}

impl SourcePosition {
    pub unsafe fn InliningStack_OptimizedCompilationInfo_ptr(
        ret: *mut vector_SourcePositionInfo,
        this: *const Self,
        isolate: *mut Isolate,
        cinfo: *mut OptimizedCompilationInfo,
    ) {
        let mut pos = *this;
        *ret = vector_SourcePositionInfo::new();
        let _stack = rt::guard(ret);
        while pos.isInlined() {
            let inl: *const OptimizedCompilationInfo_InlinedFunctionHolder = vector_InlinedFunctionHolder::op_index(
                OptimizedCompilationInfo::inlined_functions(cinfo),
                pos.InliningId() as usize,
            );
            {
                let mut t_1 = rt::room!(SourcePositionInfo);
                SourcePositionInfo::ctor(
                    &raw mut t_1,
                    isolate,
                    pos,
                    DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo((*inl).shared_info),
                );
                vector_SourcePositionInfo::push_back(ret, &raw mut t_1);
            }
            pos = (*inl).position.position;
        }
        {
            let mut t_2 = rt::room!(SourcePositionInfo);
            SourcePositionInfo::ctor(
                &raw mut t_2,
                isolate,
                pos,
                DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(OptimizedCompilationInfo::shared_info(cinfo)),
            );
            vector_SourcePositionInfo::push_back(ret, &raw mut t_2);
        }
        _stack.forget();
    }

    pub unsafe fn InliningStack(
        ret: *mut vector_SourcePositionInfo,
        this: *const Self,
        isolate: *mut Isolate,
        code: Tagged_Code,
    ) {
        let deopt_data = Handle_DeoptimizationData::new_Tagged_DeoptimizationData(
            Code::deoptimization_data(code.op_arrow()),
            isolate,
        );
        let mut pos = *this;
        *ret = vector_SourcePositionInfo::new();
        let _stack = rt::guard(ret);
        while pos.isInlined() {
            let inl = PodArrayBase_InliningPosition_9040::get(
                DeoptimizationData::InliningPositions(deopt_data.op_arrow().op_arrow()).op_arrow()
                    as *mut PodArrayBase_InliningPosition_9040,
                pos.InliningId() as u32,
            );
            let function = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
                DeoptimizationData::GetInlinedFunction(deopt_data.op_arrow().op_arrow(), inl.inlined_function_id),
                isolate,
            );
            {
                let mut t_1 = rt::room!(SourcePositionInfo);
                SourcePositionInfo::ctor(&raw mut t_1, isolate, pos, function);
                vector_SourcePositionInfo::push_back(ret, &raw mut t_1);
            }
            pos = inl.position;
        }
        let function = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
            DeoptimizationData::GetSharedFunctionInfo(deopt_data.op_arrow().op_arrow()),
            isolate,
        );
        {
            let mut t_2 = rt::room!(SourcePositionInfo);
            SourcePositionInfo::ctor(&raw mut t_2, isolate, pos, function);
            vector_SourcePositionInfo::push_back(ret, &raw mut t_2);
        }
        _stack.forget();
    }

    pub unsafe fn FirstInfo(this: *const Self, isolate: *mut Isolate, code: Tagged_Code) -> SourcePositionInfo {
        let deopt_data = Code::deoptimization_data(code.op_arrow());
        let pos = *this;
        if pos.isInlined() {
            let inl = PodArrayBase_InliningPosition_9040::get(
                DeoptimizationData::InliningPositions(deopt_data.op_arrow()).op_arrow()
                    as *mut PodArrayBase_InliningPosition_9040,
                pos.InliningId() as u32,
            );
            let function = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
                DeoptimizationData::GetInlinedFunction(deopt_data.op_arrow(), inl.inlined_function_id),
                isolate,
            );
            return {
                let mut v_1 = rt::room!(SourcePositionInfo);
                SourcePositionInfo::ctor(&raw mut v_1, isolate, pos, function);
                v_1
            };
        }
        let function = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
            DeoptimizationData::GetSharedFunctionInfo(deopt_data.op_arrow()),
            isolate,
        );
        {
            let mut v_2 = rt::room!(SourcePositionInfo);
            SourcePositionInfo::ctor(&raw mut v_2, isolate, pos, function);
            v_2
        }
    }

    pub unsafe fn Print_Tagged_SharedFunctionInfo(
        this: *const Self,
        out: *mut ostream,
        function: Tagged_SharedFunctionInfo,
    ) {
        let mut pos = Script_PositionInfo::new();
        let mut source_name = Tagged_Object::new();
        if IsScript_Tagged_HeapObject(SharedFunctionInfo::script(function.op_arrow())) {
            let script = Cast_Script_HeapObject_Tagged(
                SharedFunctionInfo::script(function.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            source_name = Script::name(script.op_arrow());
            Script::GetPositionInfo(
                script.op_arrow(),
                (*this).ScriptOffset(),
                &raw mut pos,
                script_offset_flag::kWithOffset,
            );
        }
        op_shl_char_traits_i8_i8_ptr(out, c"<".as_ptr());
        if IsString(source_name) {
            op_shl_char_traits_i8_i8_ptr(
                out,
                rt::scoped(String_::ToCString(
                    Cast_String__Object_Tagged(source_name, SourceLocation::CurrentIfDebug()).op_arrow(),
                    std::ptr::null_mut::<usize>(),
                ))
                .0
                .get(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(out, c"unknown".as_ptr());
        }
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(out, c":".as_ptr()), pos.line.wrapping_add(1)),
                    c":".as_ptr(),
                ),
                pos.column.wrapping_add(1),
            ),
            c">".as_ptr(),
        );
    }

    pub unsafe fn PrintJson(this: *const Self, out: *mut ostream) {
        if (*this).IsExternal() {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(
                                        ostream::op_shl_i32(
                                            op_shl_char_traits_i8_i8_ptr(out, c"{ \"line\" : ".as_ptr()),
                                            (*this).ExternalLine(),
                                        ),
                                        c", ".as_ptr(),
                                    ),
                                    c"  \"fileId\" : ".as_ptr(),
                                ),
                                (*this).ExternalFileId(),
                            ),
                            c", ".as_ptr(),
                        ),
                        c"  \"inliningId\" : ".as_ptr(),
                    ),
                    (*this).InliningId(),
                ),
                c"}".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(
                                op_shl_char_traits_i8_i8_ptr(out, c"{ \"scriptOffset\" : ".as_ptr()),
                                (*this).ScriptOffset(),
                            ),
                            c", ".as_ptr(),
                        ),
                        c"  \"inliningId\" : ".as_ptr(),
                    ),
                    (*this).InliningId(),
                ),
                c"}".as_ptr(),
            );
        }
    }

    pub unsafe fn Print(this: *const Self, out: *mut ostream, code: Tagged_Code) {
        let deopt_data = Code::deoptimization_data(code.op_arrow());
        if !(*this).isInlined() {
            let function = DeoptimizationData::GetSharedFunctionInfo(deopt_data.op_arrow());
            Self::Print_Tagged_SharedFunctionInfo(this, out, function);
        } else {
            let inl = PodArrayBase_InliningPosition_9040::get(
                DeoptimizationData::InliningPositions(deopt_data.op_arrow()).op_arrow()
                    as *mut PodArrayBase_InliningPosition_9040,
                (*this).InliningId() as u32,
            );
            if inl.inlined_function_id == -1 {
                op_shl(out, this);
            } else {
                let function = DeoptimizationData::GetInlinedFunction(deopt_data.op_arrow(), inl.inlined_function_id);
                Self::Print_Tagged_SharedFunctionInfo(this, out, function);
            }
            op_shl_char_traits_i8_i8_ptr(out, c" inlined at ".as_ptr());
            Self::Print(&raw const inl.position, out, code);
        }
    }
}

impl SourcePositionInfo {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        pos: SourcePosition,
        sfi: DirectHandle_SharedFunctionInfo,
    ) {
        (*this).position = pos;
        (*this).shared = indirect_handle_SharedFunctionInfo(sfi, isolate);
        (*this).script = Handle_Script::new();
        (*this).line = -1;
        (*this).column = -1;
        if sfi.is_null() {
            return;
        }
        let maybe_script = Tagged_Object::new_TaggedImpl_1_usize(
            SharedFunctionInfo::script(sfi.op_arrow().op_arrow().op_arrow()).base,
        );
        if !IsScript(maybe_script) {
            return;
        }
        (*this).script =
            handle_Script(Cast_Script_Object_Tagged(maybe_script, SourceLocation::CurrentIfDebug()), isolate);
        let mut info = Script_PositionInfo::new();
        if Script::GetPositionInfo_DirectHandle_Script(
            DirectHandle_Script::new_Script((*this).script),
            pos.ScriptOffset(),
            &raw mut info,
            script_offset_flag::kWithOffset,
        ) {
            (*this).line = info.line;
            (*this).column = info.column;
        }
    }
}

// SourcePosition stores
// - is_external (1 bit true/false)
//
// - if is_external is true:
// - external_line (20 bits, non-negative int)
// - external_file_id (10 bits, non-negative int)
//
// - if is_external is false:
// - script_offset (30 bit non-negative int or kNoSourcePosition)
//
// - In both cases, there is an inlining_id.
// - inlining_id (16 bit non-negative int or kNotInlined).
//
// An "external" SourcePosition is one given by a file_id and a line,
// suitable for embedding references to .cc or .tq files.
// Otherwise, a SourcePosition contains an offset into a JavaScript
// file.
//
// A defined inlining_id refers to positions in
// OptimizedCompilationInfo::inlined_functions or
// DeoptimizationData::InliningPositions, depending on the compilation stage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePosition {
    // Leaving the highest bit untouched to allow for signed conversion.
    pub value_: usize,
}

impl SourcePosition {
    #[inline]
    pub unsafe fn new(script_offset: i32, inlining_id: i32) -> Self {
        let mut this = Self { value_: 0 };
        Self::SetIsExternal(&raw mut this, false);
        Self::SetScriptOffset(&raw mut this, script_offset);
        Self::SetInliningId(&raw mut this, inlining_id);
        this
    }

    // External SourcePositions should use the following method to construct
    // SourcePositions to avoid confusion.
    #[inline]
    pub unsafe fn External(line: i32, file_id: i32) -> Self { Self::new_i32(line, file_id, Self::kNotInlined) }

    #[inline]
    pub unsafe fn Unknown() -> Self { Self::new(kNoSourcePosition, Self::kNotInlined) }

    #[inline]
    pub unsafe fn IsKnown(self) -> bool { self.raw() != Self::Unknown().raw() }

    #[inline]
    pub unsafe fn isInlined(self) -> bool {
        if self.IsExternal() {
            return false;
        }
        self.InliningId() != Self::kNotInlined
    }

    #[inline]
    pub unsafe fn IsExternal(self) -> bool { BitField_bool_0_1_usize::decode(self.value_) }

    #[inline]
    pub unsafe fn IsJavaScript(self) -> bool { !self.IsExternal() }

    #[inline]
    pub unsafe fn ExternalLine(self) -> i32 { BitField_i32_1_20_usize::decode(self.value_) }

    #[inline]
    pub unsafe fn ExternalFileId(self) -> i32 { BitField_i32_21_10_usize::decode(self.value_) }

    #[inline]
    pub unsafe fn ScriptOffset(self) -> i32 { BitField_i32_1_30_usize::decode(self.value_).wrapping_sub(1) }

    #[inline]
    pub unsafe fn InliningId(self) -> i32 { BitField_i32_31_16_usize::decode(self.value_).wrapping_sub(1) }

    #[inline]
    pub unsafe fn SetIsExternal(this: *mut Self, external: bool) {
        (*this).value_ = BitField_bool_0_1_usize::update((*this).value_, external);
    }

    #[inline]
    pub unsafe fn SetExternalLine(this: *mut Self, line: i32) {
        (*this).value_ = BitField_i32_1_20_usize::update((*this).value_, line);
    }

    #[inline]
    pub unsafe fn SetExternalFileId(this: *mut Self, file_id: i32) {
        (*this).value_ = BitField_i32_21_10_usize::update((*this).value_, file_id);
    }

    #[inline]
    pub unsafe fn SetScriptOffset(this: *mut Self, script_offset: i32) {
        (*this).value_ = BitField_i32_1_30_usize::update((*this).value_, script_offset.wrapping_add(1));
    }

    #[inline]
    pub unsafe fn SetInliningId(this: *mut Self, inlining_id: i32) {
        (*this).value_ = BitField_i32_31_16_usize::update((*this).value_, inlining_id.wrapping_add(1));
    }

    #[inline]
    pub unsafe fn MaxInliningId() -> i32 { BitField_i32_31_16_usize::kMax as i32 }

    pub const kNotInlined: i32 = -1;
}

pub static SourcePosition_kNotInlined_: rt::Const<i32> = rt::Const::new(SourcePosition::kNotInlined);

impl SourcePosition {
    #[inline]
    pub unsafe fn raw(self) -> isize { self.value_ as isize }

    #[inline]
    pub unsafe fn FromRaw(raw: isize) -> Self {
        let mut position = Self::Unknown();
        position.value_ = raw as usize;
        position
    }

    // Used by SourcePosition::External(line, file_id).
    #[inline]
    pub unsafe fn new_i32(line: i32, file_id: i32, inlining_id: i32) -> Self {
        let mut this = Self { value_: 0 };
        Self::SetIsExternal(&raw mut this, true);
        Self::SetExternalLine(&raw mut this, line);
        Self::SetExternalFileId(&raw mut this, file_id);
        Self::SetInliningId(&raw mut this, inlining_id);
        this
    }
}

#[inline]
pub unsafe fn op_eq(lhs: SourcePosition, rhs: SourcePosition) -> bool { lhs.raw() == rhs.raw() }

#[inline]
pub unsafe fn op_ne(lhs: SourcePosition, rhs: SourcePosition) -> bool { !op_eq(lhs, rhs) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InliningPosition {
    // position of the inlined call
    pub position: SourcePosition,
    // references position in DeoptimizationData::literals()
    pub inlined_function_id: i32,
}

impl InliningPosition {
    #[inline]
    pub unsafe fn new() -> Self { Self { position: SourcePosition::Unknown(), inlined_function_id: 0 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInliningPosition {
    // Non-canonicalized (module-specific) index of the inlined function.
    pub inlinee_func_index: i32,
    // Whether the call was a tail call.
    pub was_tail_call: bool,
    // Source location of the caller.
    pub caller_pos: SourcePosition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionInfo {
    pub position: SourcePosition,
    pub shared: Handle_SharedFunctionInfo,
    pub script: Handle_Script,
    pub line: i32,
    pub column: i32,
}
