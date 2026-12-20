// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/source-position.cc, src/codegen/source-position.h

use crate::experimental::redline::fast::scope::New;
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::vector::{VectorInlinedFunctionHolder, VectorSourcePositionInfo};
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_21, BIT_FIELD_SHIFT_31, BitFieldBool0Usize, BitFieldI32_1_20,
    BitFieldI32_1_30, BitFieldI32_21, BitFieldI32_31_16,
};
use crate::src::codegen::optimized_compilation_info::{InlinedFunctionHolder, OptimizedCompilationInfo};
use crate::src::common::globals::NO_SOURCE_POSITION;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, handle, indirect_handle_with_isolate};
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::deoptimization_data::DeoptimizationData;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::{HeapObject, is_script, is_script_heap_object, is_string};
use crate::src::objects::objects::Object;
use crate::src::objects::pod_array::PodArrayBase;
use crate::src::objects::script::{OffsetFlag, Script, ScriptPositionInfo};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};

/// SourcePosition stores
/// - is_external (1 bit true/false)
///
/// - if is_external is true:
/// - external_line (20 bits, non-negative int)
/// - external_file_id (10 bits, non-negative int)
///
/// - if is_external is false:
/// - script_offset (30 bit non-negative int or NO_SOURCE_POSITION)
///
/// - In both cases, there is an inlining_id.
/// - inlining_id (16 bit non-negative int or NOT_INLINED).
///
/// An "external" SourcePosition is one given by a file_id and a line,
/// suitable for embedding references to .cc or .tq files.
/// Otherwise, a SourcePosition contains an offset into a JavaScript
/// file.
///
/// A defined inlining_id refers to positions in
/// OptimizedCompilationInfo::inlined_functions or
/// DeoptimizationData::inlining_positions, depending on the compilation stage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePosition {
    /// Leaving the highest bit untouched to allow for signed conversion.
    pub value: usize,
}
const _: () = assert!(NO_SOURCE_POSITION == -1);

impl SourcePosition {
    #[inline]
    pub unsafe fn new(script_offset: i32, inlining_id: i32) -> Self {
        let mut this = Self { value: 0 };
        Self::set_is_external(&raw mut this, false);
        Self::set_script_offset(&raw mut this, script_offset);
        Self::set_inlining_id(&raw mut this, inlining_id);
        this
    }

    /// External SourcePositions should use the following method to construct
    /// SourcePositions to avoid confusion.
    #[inline]
    pub unsafe fn external(line: i32, file_id: i32) -> Self { Self::with_inlining_id(line, file_id, Self::NOT_INLINED) }

    #[inline]
    pub unsafe fn unknown() -> Self { Self::new(NO_SOURCE_POSITION, Self::NOT_INLINED) }

    #[inline]
    pub unsafe fn is_known(self) -> bool { self.raw() != Self::unknown().raw() }

    #[inline]
    pub unsafe fn is_inlined(self) -> bool {
        if self.is_external() {
            return false;
        }
        self.inlining_id() != Self::NOT_INLINED
    }

    #[inline]
    pub unsafe fn is_external(self) -> bool {
        BitFieldBool0Usize::decode_usize::<{ BitFieldBool0Usize::MASK_BOOL }>(self.value)
    }

    #[inline]
    pub unsafe fn is_java_script(self) -> bool { !self.is_external() }

    #[inline]
    pub unsafe fn external_line(self) -> i32 {
        BitFieldI32_1_20::decode_usize_2::<{ BitFieldI32_1_20::MASK_I32 }, { BIT_FIELD_SHIFT_1 }>(self.value)
    }

    #[inline]
    pub unsafe fn external_file_id(self) -> i32 {
        BitFieldI32_21::decode_usize_2::<{ BitFieldI32_21::MASK_I32 }, { BIT_FIELD_SHIFT_21 }>(self.value)
    }

    #[inline]
    pub unsafe fn script_offset(self) -> i32 {
        BitFieldI32_1_30::decode_usize_2::<{ BitFieldI32_1_30::MASK_I32 }, { BIT_FIELD_SHIFT_1 }>(self.value)
            .wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn inlining_id(self) -> i32 {
        BitFieldI32_31_16::decode_usize_2::<{ BitFieldI32_31_16::MASK_I32 }, { BIT_FIELD_SHIFT_31 }>(self.value)
            .wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn set_is_external(this: *mut Self, external: bool) {
        (*this).value = BitFieldBool0Usize::update_usize::<{ BitFieldBool0Usize::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_0 }>(
            (*this).value,
            external,
        );
    }

    #[inline]
    pub unsafe fn set_external_line(this: *mut Self, line: i32) {
        (*this).value = BitFieldI32_1_20::update_usize::<
            { BitFieldI32_1_20::MASK_I32 },
            { BitFieldI32_1_20::MAX },
            { BIT_FIELD_SHIFT_1 },
        >((*this).value, line);
    }

    #[inline]
    pub unsafe fn set_external_file_id(this: *mut Self, file_id: i32) {
        (*this).value = BitFieldI32_21::update_usize::<
            { BitFieldI32_21::MASK_I32 },
            { BitFieldI32_21::MAX },
            { BIT_FIELD_SHIFT_21 },
        >((*this).value, file_id);
    }

    #[inline]
    pub unsafe fn set_script_offset(this: *mut Self, script_offset: i32) {
        (*this).value = BitFieldI32_1_30::update_usize::<
            { BitFieldI32_1_30::MASK_I32 },
            { BitFieldI32_1_30::MAX },
            { BIT_FIELD_SHIFT_1 },
        >((*this).value, script_offset.wrapping_add(1));
    }

    #[inline]
    pub unsafe fn set_inlining_id(this: *mut Self, inlining_id: i32) {
        (*this).value = BitFieldI32_31_16::update_usize::<
            { BitFieldI32_31_16::MASK_I32 },
            { BitFieldI32_31_16::MAX },
            { BIT_FIELD_SHIFT_31 },
        >((*this).value, inlining_id.wrapping_add(1));
    }

    #[inline]
    pub unsafe fn max_inlining_id() -> i32 { BitFieldI32_31_16::MAX as i32 }

    pub const NOT_INLINED: i32 = -1;
}

pub static NOT_INLINED_STATIC: rt::Const<i32> = rt::Const::new(SourcePosition::NOT_INLINED);

impl SourcePosition {
    #[inline]
    pub unsafe fn raw(self) -> isize { self.value as isize }

    #[inline]
    pub unsafe fn from_raw(raw: isize) -> Self {
        let mut position = Self::unknown();
        position.value = raw as usize;
        position
    }

    /// Used by SourcePosition::External(line, file_id).
    #[inline]
    pub unsafe fn with_inlining_id(line: i32, file_id: i32, inlining_id: i32) -> Self {
        let mut this = Self { value: 0 };
        Self::set_is_external(&raw mut this, true);
        Self::set_external_line(&raw mut this, line);
        Self::set_external_file_id(&raw mut this, file_id);
        Self::set_inlining_id(&raw mut this, inlining_id);
        this
    }
}

#[inline]
pub unsafe fn eq(lhs: SourcePosition, rhs: SourcePosition) -> bool { lhs.raw() == rhs.raw() }

#[inline]
pub unsafe fn ne(lhs: SourcePosition, rhs: SourcePosition) -> bool { !eq(lhs, rhs) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InliningPosition {
    /// position of the inlined call
    pub position: SourcePosition,
    /// references position in DeoptimizationData::literals()
    pub inlined_function_id: i32,
}

impl InliningPosition {
    #[inline]
    pub unsafe fn new() -> Self { Self { position: SourcePosition::unknown(), inlined_function_id: 0 } }
}

impl New for InliningPosition {
    #[inline(always)]
    unsafe fn new() -> Self { InliningPosition::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInliningPosition {
    /// Non-canonicalized (module-specific) index of the inlined function.
    pub inlinee_func_index: i32,
    /// Whether the call was a tail call.
    pub was_tail_call: bool,
    /// Source location of the caller.
    pub caller_pos: SourcePosition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionInfo {
    pub position: SourcePosition,
    pub shared: Handle<SharedFunctionInfo>,
    pub script: Handle<Script>,
    pub line: i32,
    pub column: i32,
}

pub unsafe fn print_source_position_info(
    out: *mut basic_ostream,
    pos: *const SourcePositionInfo,
) -> *mut basic_ostream {
    print_str(out, c"<".as_ptr());
    if !(*pos).script.base.is_null() && is_string(Script::name((*pos).script.arrow().arrow())) {
        print_str(
            out,
            rt::scoped(String::to_c_string(
                cast::<TaggedObject, Tagged<String>, String, Object>(Script::name((*pos).script.arrow().arrow()))
                    .arrow(),
                std::ptr::null_mut::<usize>(),
            ))
            .0
            .get(),
        );
    } else {
        print_str(out, c"unknown".as_ptr());
    }
    print_str(
        basic_ostream::shl_i32(
            print_str(
                basic_ostream::shl_i32(print_str(out, c":".as_ptr()), (*pos).line.wrapping_add(1)),
                c":".as_ptr(),
            ),
            (*pos).column.wrapping_add(1),
        ),
        c">".as_ptr(),
    );
    out
}

pub unsafe fn print_source_position_info_vector(
    out: *mut basic_ostream,
    stack: *const VectorSourcePositionInfo,
) -> *mut basic_ostream {
    let mut first = true;
    for pos in
        rt::each(VectorSourcePositionInfo::begin_const(stack).__i, VectorSourcePositionInfo::end_const(stack).__i)
    {
        if !first {
            print_str(out, c" inlined at ".as_ptr());
        }
        print_source_position_info(out, pos);
        first = false;
    }
    out
}

pub unsafe fn print_source_position(out: *mut basic_ostream, pos: *const SourcePosition) -> *mut basic_ostream {
    if (*pos).is_inlined() {
        print_str(basic_ostream::shl_i32(print_str(out, c"<inlined(".as_ptr()), (*pos).inlining_id()), c"):".as_ptr());
    } else {
        print_str(out, c"<not inlined:".as_ptr());
    }
    if (*pos).is_external() {
        print_str(
            basic_ostream::shl_i32(
                print_str(basic_ostream::shl_i32(out, (*pos).external_line()), c", ".as_ptr()),
                (*pos).external_file_id(),
            ),
            c">".as_ptr(),
        );
    } else {
        print_str(basic_ostream::shl_i32(out, (*pos).script_offset()), c">".as_ptr());
    }
    out
}

impl SourcePosition {
    pub unsafe fn inlining_stack(
        ret: *mut VectorSourcePositionInfo,
        this: *const Self,
        isolate: *mut Isolate,
        cinfo: *mut OptimizedCompilationInfo,
    ) {
        let mut pos = *this;
        *ret = VectorSourcePositionInfo::new();
        let _stack = rt::guard(ret);
        while pos.is_inlined() {
            let inl = VectorInlinedFunctionHolder::index(
                OptimizedCompilationInfo::inlined_functions(cinfo),
                pos.inlining_id() as usize,
            ) as *const InlinedFunctionHolder;
            {
                rt::local!(
                    t = SourcePositionInfo::construct(
                        isolate,
                        pos,
                        DirectHandle::<SharedFunctionInfo>::from_handle((*inl).shared_info)
                    )
                );
                VectorSourcePositionInfo::push_back_move_move_2(ret, t);
            }
            pos = (*inl).position.position;
        }
        {
            rt::local!(
                t = SourcePositionInfo::construct(
                    isolate,
                    pos,
                    DirectHandle::<SharedFunctionInfo>::from_handle(OptimizedCompilationInfo::shared_info(cinfo))
                )
            );
            VectorSourcePositionInfo::push_back_move_move_2(ret, t);
        }
        core::mem::forget(_stack);
    }

    /// Assumes that the code object is optimized.
    pub unsafe fn inlining_stack_code(
        ret: *mut VectorSourcePositionInfo,
        this: *const Self,
        isolate: *mut Isolate,
        code: Tagged<Code>,
    ) {
        let deopt_data = Handle::<DeoptimizationData>::with_object(Code::deoptimization_data(code.arrow()), isolate);
        let mut pos = *this;
        *ret = VectorSourcePositionInfo::new();
        let _stack = rt::guard(ret);
        while pos.is_inlined() {
            let inl = PodArrayBase::<InliningPosition, TrustedByteArray>::get(
                DeoptimizationData::inlining_positions(deopt_data.arrow().arrow()).arrow()
                    as *mut PodArrayBase<InliningPosition, TrustedByteArray>,
                pos.inlining_id() as u32,
            );
            let function = DirectHandle::<SharedFunctionInfo>::with_object(
                DeoptimizationData::get_inlined_function(deopt_data.arrow().arrow(), inl.inlined_function_id),
                isolate,
            );
            {
                rt::local!(t = SourcePositionInfo::construct(isolate, pos, function));
                VectorSourcePositionInfo::push_back_move_move_2(ret, t);
            }
            pos = inl.position;
        }
        let function = DirectHandle::<SharedFunctionInfo>::with_object(
            DeoptimizationData::get_shared_function_info(deopt_data.arrow().arrow()),
            isolate,
        );
        {
            rt::local!(t = SourcePositionInfo::construct(isolate, pos, function));
            VectorSourcePositionInfo::push_back_move_move_2(ret, t);
        }
        core::mem::forget(_stack);
    }

    pub unsafe fn first_info(this: *const Self, isolate: *mut Isolate, code: Tagged<Code>) -> SourcePositionInfo {
        let deopt_data = Code::deoptimization_data(code.arrow());
        let pos = *this;
        if pos.is_inlined() {
            let inl = PodArrayBase::<InliningPosition, TrustedByteArray>::get(
                DeoptimizationData::inlining_positions(deopt_data.arrow()).arrow()
                    as *mut PodArrayBase<InliningPosition, TrustedByteArray>,
                pos.inlining_id() as u32,
            );
            let function = DirectHandle::<SharedFunctionInfo>::with_object(
                DeoptimizationData::get_inlined_function(deopt_data.arrow(), inl.inlined_function_id),
                isolate,
            );
            return {
                rt::local!(v = SourcePositionInfo::construct(isolate, pos, function));
                *v
            };
        }
        let function = DirectHandle::<SharedFunctionInfo>::with_object(
            DeoptimizationData::get_shared_function_info(deopt_data.arrow()),
            isolate,
        );
        {
            rt::local!(v = SourcePositionInfo::construct(isolate, pos, function));
            *v
        }
    }

    pub unsafe fn print(this: *const Self, out: *mut basic_ostream, function: Tagged<SharedFunctionInfo>) {
        let mut pos = ScriptPositionInfo::new();
        let mut source_name = TaggedObject::new();
        if is_script_heap_object(SharedFunctionInfo::script(function.arrow())) {
            let script = cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                function.arrow(),
            ));
            source_name = Script::name(script.arrow());
            Script::get_position_info(script.arrow(), (*this).script_offset(), &raw mut pos, OffsetFlag::WithOffset);
        }
        print_str(out, c"<".as_ptr());
        if is_string(source_name) {
            print_str(
                out,
                rt::scoped(String::to_c_string(
                    cast::<TaggedObject, Tagged<String>, String, Object>(source_name).arrow(),
                    std::ptr::null_mut::<usize>(),
                ))
                .0
                .get(),
            );
        } else {
            print_str(out, c"unknown".as_ptr());
        }
        print_str(
            basic_ostream::shl_i32(
                print_str(
                    basic_ostream::shl_i32(print_str(out, c":".as_ptr()), pos.line.wrapping_add(1)),
                    c":".as_ptr(),
                ),
                pos.column.wrapping_add(1),
            ),
            c">".as_ptr(),
        );
    }

    pub unsafe fn print_json(this: *const Self, out: *mut basic_ostream) {
        if (*this).is_external() {
            print_str(
                basic_ostream::shl_i32(
                    print_str(
                        print_str(
                            basic_ostream::shl_i32(
                                print_str(
                                    print_str(
                                        basic_ostream::shl_i32(
                                            print_str(out, c"{ \"line\" : ".as_ptr()),
                                            (*this).external_line(),
                                        ),
                                        c", ".as_ptr(),
                                    ),
                                    c"  \"fileId\" : ".as_ptr(),
                                ),
                                (*this).external_file_id(),
                            ),
                            c", ".as_ptr(),
                        ),
                        c"  \"inliningId\" : ".as_ptr(),
                    ),
                    (*this).inlining_id(),
                ),
                c"}".as_ptr(),
            );
        } else {
            print_str(
                basic_ostream::shl_i32(
                    print_str(
                        print_str(
                            basic_ostream::shl_i32(
                                print_str(out, c"{ \"scriptOffset\" : ".as_ptr()),
                                (*this).script_offset(),
                            ),
                            c", ".as_ptr(),
                        ),
                        c"  \"inliningId\" : ".as_ptr(),
                    ),
                    (*this).inlining_id(),
                ),
                c"}".as_ptr(),
            );
        }
    }

    pub unsafe fn print_code(this: *const Self, out: *mut basic_ostream, code: Tagged<Code>) {
        let deopt_data = Code::deoptimization_data(code.arrow());
        if !(*this).is_inlined() {
            let function = DeoptimizationData::get_shared_function_info(deopt_data.arrow());
            Self::print(this, out, function);
        } else {
            let inl = PodArrayBase::<InliningPosition, TrustedByteArray>::get(
                DeoptimizationData::inlining_positions(deopt_data.arrow()).arrow()
                    as *mut PodArrayBase<InliningPosition, TrustedByteArray>,
                (*this).inlining_id() as u32,
            );
            if inl.inlined_function_id == -1 {
                print_source_position(out, this);
            } else {
                let function = DeoptimizationData::get_inlined_function(deopt_data.arrow(), inl.inlined_function_id);
                Self::print(this, out, function);
            }
            print_str(out, c" inlined at ".as_ptr());
            Self::print_code(&raw const inl.position, out, code);
        }
    }
}

impl SourcePositionInfo {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        pos: SourcePosition,
        sfi: DirectHandle<SharedFunctionInfo>,
    ) {
        (*this).position = pos;
        (*this).shared = indirect_handle_with_isolate::<SharedFunctionInfo>(sfi, isolate);
        (*this).script = Handle::<Script>::new();
        (*this).line = -1;
        (*this).column = -1;
        if sfi.is_null() {
            return;
        }
        let maybe_script = TaggedObject::from_tagged_impl(SharedFunctionInfo::script(sfi.arrow().arrow().arrow()).base);
        if !is_script(maybe_script) {
            return;
        }
        (*this).script = handle::<Tagged<Script>, Script>(
            cast::<TaggedObject, Tagged<Script>, Script, Object>(maybe_script),
            isolate,
        );
        let mut info = ScriptPositionInfo::new();
        if Script::get_position_info_script(
            DirectHandle::<Script>::from_handle((*this).script),
            pos.script_offset(),
            &raw mut info,
            OffsetFlag::WithOffset,
        ) {
            (*this).line = info.line;
            (*this).column = info.column;
        }
    }
}
