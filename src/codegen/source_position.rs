// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/source-position.cc, src/codegen/source-position.h

use crate::include::v8_maybe::New;
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::vector::vector;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_21, BIT_FIELD_SHIFT_31, BitField};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::NO_SOURCE_POSITION;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle_2, handle, indirect_handle_with_isolate};
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::heap_object::{HeapObject, is_script, is_script_heap_object, is_string};
use crate::src::objects::objects::Object;
use crate::src::objects::script::{OffsetFlag, Script, ScriptPositionInfo};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use rt::{Place as _, Ptr, Text as _};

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
        let this = Self { value: 0 };
        this.set_is_external(false);
        this.set_script_offset(script_offset);
        this.set_inlining_id(inlining_id);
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
        BitField::<bool, 0, 1, usize>::decode::<{ BitField::<bool, 0, 1, usize>::MASK_BOOL }>(self.value)
    }

    #[inline]
    pub unsafe fn is_java_script(self) -> bool { !self.is_external() }

    #[inline]
    // DCHECK(is_external());
    pub unsafe fn external_line(self) -> i32 {
        BitField::<i32, 1, 20, usize>::decode::<{ BitField::<i32, 1, 20, usize>::MASK_I32 }, { BIT_FIELD_SHIFT_1 }>(
            self.value,
        )
    }

    #[inline]
    // DCHECK(is_external());
    pub unsafe fn external_file_id(self) -> i32 {
        BitField::<i32, 21, 10, usize>::decode::<{ BitField::<i32, 21, 10, usize>::MASK_I32 }, { BIT_FIELD_SHIFT_21 }>(
            self.value,
        )
    }

    #[inline]
    // DCHECK(is_java_script());
    pub unsafe fn script_offset(self) -> i32 {
        BitField::<i32, 1, 30, usize>::decode::<{ BitField::<i32, 1, 30, usize>::MASK_I32 }, { BIT_FIELD_SHIFT_1 }>(
            self.value,
        )
        .wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn inlining_id(self) -> i32 {
        BitField::<i32, 31, 16, usize>::decode::<{ BitField::<i32, 31, 16, usize>::MASK_I32 }, { BIT_FIELD_SHIFT_31 }>(
            self.value,
        )
        .wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn set_is_external(&self, external: bool) {
        self.m().value = BitField::<bool, 0, 1, usize>::update::<
            { BitField::<bool, 0, 1, usize>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_0 },
        >(self.value, external);
    }

    #[inline]
    pub unsafe fn set_external_line(&self, line: i32) {
        rt::dcheck!(self.is_external());
        self.m().value = BitField::<i32, 1, 20, usize>::update::<
            { BitField::<i32, 1, 20, usize>::MASK_I32 },
            { BitField::<i32, 1, 20, usize>::MAX },
            { BIT_FIELD_SHIFT_1 },
        >(self.value, line);
    }

    #[inline]
    pub unsafe fn set_external_file_id(&self, file_id: i32) {
        rt::dcheck!(self.is_external());
        self.m().value = BitField::<i32, 21, 10, usize>::update::<
            { BitField::<i32, 21, 10, usize>::MASK_I32 },
            { BitField::<i32, 21, 10, usize>::MAX },
            { BIT_FIELD_SHIFT_21 },
        >(self.value, file_id);
    }

    #[inline]
    pub unsafe fn set_script_offset(&self, script_offset: i32) {
        rt::dcheck!(self.is_java_script());
        rt::dcheck!(script_offset >= NO_SOURCE_POSITION);
        self.m().value = BitField::<i32, 1, 30, usize>::update::<
            { BitField::<i32, 1, 30, usize>::MASK_I32 },
            { BitField::<i32, 1, 30, usize>::MAX },
            { BIT_FIELD_SHIFT_1 },
        >(self.value, script_offset.wrapping_add(1));
    }

    #[inline]
    pub unsafe fn set_inlining_id(&self, inlining_id: i32) {
        rt::dcheck!(inlining_id >= Self::NOT_INLINED);
        self.m().value = BitField::<i32, 31, 16, usize>::update::<
            { BitField::<i32, 31, 16, usize>::MASK_I32 },
            { BitField::<i32, 31, 16, usize>::MAX },
            { BIT_FIELD_SHIFT_31 },
        >(self.value, inlining_id.wrapping_add(1));
    }

    #[inline]
    pub unsafe fn max_inlining_id() -> i32 { BitField::<i32, 31, 16, usize>::MAX as i32 }

    pub const NOT_INLINED: i32 = -1;
}

pub static NOT_INLINED_STATIC: rt::Const<i32> = rt::Const::new(SourcePosition::NOT_INLINED);

impl SourcePosition {
    #[inline]
    pub unsafe fn raw(self) -> isize { self.value as isize }

    #[inline]
    pub unsafe fn from_raw(raw: isize) -> Self {
        let mut position = Self::unknown();
        rt::dcheck!(raw >= 0);
        position.value = raw as usize;
        position
    }

    /// Used by SourcePosition::External(line, file_id).
    #[inline]
    pub unsafe fn with_inlining_id(line: i32, file_id: i32, inlining_id: i32) -> Self {
        let this = Self { value: 0 };
        this.set_is_external(true);
        this.set_external_line(line);
        this.set_external_file_id(file_id);
        this.set_inlining_id(inlining_id);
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

rt::forward!(InliningPosition as New: new() -> Self = Self::new);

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
    pub shared: Handle_2<SharedFunctionInfo>,
    pub script: Handle_2<Script>,
    pub line: i32,
    pub column: i32,
}

pub unsafe fn print_source_position_info(out: Ptr<ostream>, pos: Ptr<SourcePositionInfo>) -> Ptr<ostream> {
    print_str(out, c"<".p());
    if !pos.script.base.is_null() && is_string(pos.script.name()) {
        print_str(
            out,
            rt::scoped(cast::<String, Object, _, Tagged<String>>(pos.script.name()).to_c_string(Ptr::null())).0.get(),
        );
    } else {
        print_str(out, c"unknown".p());
    }
    print_str(
        print_str(print_str(out, c":".p()).shl_i32(pos.line.wrapping_add(1)), c":".p())
            .shl_i32(pos.column.wrapping_add(1)),
        c">".p(),
    );
    out
}

pub unsafe fn print_source_position_info_vector(
    out: Ptr<ostream>,
    stack: Ptr<vector<SourcePositionInfo, allocator<SourcePositionInfo>>>,
) -> Ptr<ostream> {
    let mut first = true;
    for pos in rt::each(stack.begin().__i, stack.end().__i) {
        if !first {
            print_str(out, c" inlined at ".p());
        }
        print_source_position_info(out, pos);
        first = false;
    }
    out
}

pub unsafe fn print_source_position(out: Ptr<ostream>, pos: Ptr<SourcePosition>) -> Ptr<ostream> {
    if pos.is_inlined() {
        print_str(print_str(out, c"<inlined(".p()).shl_i32(pos.inlining_id()), c"):".p());
    } else {
        print_str(out, c"<not inlined:".p());
    }
    if pos.is_external() {
        print_str(print_str(out.shl_i32(pos.external_line()), c", ".p()).shl_i32(pos.external_file_id()), c">".p());
    } else {
        print_str(out.shl_i32(pos.script_offset()), c">".p());
    }
    out
}

impl SourcePosition {
    pub unsafe fn inlining_stack(
        &self,
        ret: Ptr<vector<SourcePositionInfo, allocator<SourcePositionInfo>>>,
        isolate: Ptr<Isolate>,
        cinfo: Ptr<OptimizedCompilationInfo>,
    ) {
        let mut pos = *self;
        *ret.m() = vector::new();
        let _stack = rt::guard(ret);
        while pos.is_inlined() {
            let inl = cinfo.inlined_functions().index_mut(pos.inlining_id() as usize);
            {
                rt::local!(t, SourcePositionInfo);
                ret.push_back({
                    t.construct(isolate, pos, DirectHandle::from_handle(inl.shared_info));
                    t
                });
            }
            pos = inl.position.position;
        }
        {
            rt::local!(t, SourcePositionInfo);
            ret.push_back({
                t.construct(isolate, pos, DirectHandle::from_handle(cinfo.shared_info()));
                t
            });
        }
        core::mem::forget(_stack);
    }

    /// Assumes that the code object is optimized.
    pub unsafe fn inlining_stack_code(
        &self,
        ret: Ptr<vector<SourcePositionInfo, allocator<SourcePositionInfo>>>,
        isolate: Ptr<Isolate>,
        code: Tagged<Code>,
    ) {
        let deopt_data = Handle_2::with_object(code.deoptimization_data(), isolate);
        let mut pos = *self;
        *ret.m() = vector::new();
        let _stack = rt::guard(ret);
        while pos.is_inlined() {
            let inl = deopt_data.inlining_positions().get(pos.inlining_id() as u32);
            let function = <DirectHandle<SharedFunctionInfo>>::with_object(
                deopt_data.get_inlined_function(inl.inlined_function_id),
                isolate,
            );
            {
                rt::local!(t, SourcePositionInfo);
                ret.push_back({
                    t.construct(isolate, pos, function);
                    t
                });
            }
            pos = inl.position;
        }
        let function = <DirectHandle<SharedFunctionInfo>>::with_object(deopt_data.get_shared_function_info(), isolate);
        {
            rt::local!(t, SourcePositionInfo);
            ret.push_back({
                t.construct(isolate, pos, function);
                t
            });
        }
        core::mem::forget(_stack);
    }

    pub unsafe fn first_info(&self, isolate: Ptr<Isolate>, code: Tagged<Code>) -> SourcePositionInfo {
        let deopt_data = code.deoptimization_data();
        let pos = *self;
        if pos.is_inlined() {
            let inl = deopt_data.inlining_positions().get(pos.inlining_id() as u32);
            let function = <DirectHandle<SharedFunctionInfo>>::with_object(
                deopt_data.get_inlined_function(inl.inlined_function_id),
                isolate,
            );
            rt::local!(v = SourcePositionInfo::construct(isolate, pos, function));
            return *v;
        }
        let function = <DirectHandle<SharedFunctionInfo>>::with_object(deopt_data.get_shared_function_info(), isolate);
        rt::local!(v = SourcePositionInfo::construct(isolate, pos, function));
        *v
    }

    pub unsafe fn print(&self, out: Ptr<ostream>, function: Tagged<SharedFunctionInfo>) {
        let mut pos = ScriptPositionInfo::new();
        let mut source_name = TaggedObject::new();
        if is_script_heap_object(function.script()) {
            let script = cast::<Script, HeapObject, _, Tagged<Script>>(function.script());
            source_name = script.name();
            script.get_position_info(self.script_offset(), pos.p(), OffsetFlag::WithOffset);
        }
        print_str(out, c"<".p());
        if is_string(source_name) {
            print_str(
                out,
                rt::scoped(cast::<String, Object, _, Tagged<String>>(source_name).to_c_string(Ptr::null())).0.get(),
            );
        } else {
            print_str(out, c"unknown".p());
        }
        print_str(
            print_str(print_str(out, c":".p()).shl_i32(pos.line.wrapping_add(1)), c":".p())
                .shl_i32(pos.column.wrapping_add(1)),
            c">".p(),
        );
    }

    pub unsafe fn print_json(&self, out: Ptr<ostream>) {
        if self.is_external() {
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(print_str(out, c"{ \"line\" : ".p()).shl_i32(self.external_line()), c", ".p()),
                            c"  \"fileId\" : ".p(),
                        )
                        .shl_i32(self.external_file_id()),
                        c", ".p(),
                    ),
                    c"  \"inliningId\" : ".p(),
                )
                .shl_i32(self.inlining_id()),
                c"}".p(),
            );
        } else {
            print_str(
                print_str(
                    print_str(print_str(out, c"{ \"scriptOffset\" : ".p()).shl_i32(self.script_offset()), c", ".p()),
                    c"  \"inliningId\" : ".p(),
                )
                .shl_i32(self.inlining_id()),
                c"}".p(),
            );
        }
    }

    pub unsafe fn print_code(&self, out: Ptr<ostream>, code: Tagged<Code>) {
        let deopt_data = code.deoptimization_data();
        if !self.is_inlined() {
            let function = deopt_data.get_shared_function_info();
            self.print(out, function);
        } else {
            let inl = deopt_data.inlining_positions().get(self.inlining_id() as u32);
            if inl.inlined_function_id == -1 {
                print_source_position(out, self.p());
            } else {
                let function = deopt_data.get_inlined_function(inl.inlined_function_id);
                self.print(out, function);
            }
            print_str(out, c" inlined at ".p());
            inl.position.print_code(out, code);
        }
    }
}

impl SourcePositionInfo {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, pos: SourcePosition, sfi: DirectHandle<SharedFunctionInfo>) {
        self.m().position = pos;
        self.m().shared = indirect_handle_with_isolate(sfi, isolate);
        self.m().script = Handle_2::<Script>::new();
        self.m().line = -1;
        self.m().column = -1;
        if sfi.is_null() {
            return;
        }
        let maybe_script = TaggedObject::from_tagged_impl(sfi.script().base);
        if !is_script(maybe_script) {
            return;
        }
        self.m().script =
            handle::<_, Handle_2<Script>>(cast::<Script, Object, _, Tagged<Script>>(maybe_script), isolate);
        let mut info = ScriptPositionInfo::new();
        if Script::get_position_info_script(
            DirectHandle::from_handle(self.script),
            pos.script_offset(),
            info.p(),
            OffsetFlag::WithOffset,
        ) {
            self.m().line = info.line;
            self.m().column = info.column;
        }
    }
}
