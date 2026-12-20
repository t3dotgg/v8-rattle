// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/parsing.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::unique_ptr_Utf16CharacterStream;
use crate::opaque::ReportStatisticsModeTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::vm_state::VMState;
use crate::src::handles::handles::{DirectHandle, Handle, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, kNullMaybeHandle};
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String_;
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::parsing::parse_info::ParseInfo;
use crate::src::parsing::parser::Parser;
use crate::src::parsing::scanner_character_streams::ScannerStream;

pub unsafe fn MaybeReportStatistics(
    info: *mut ParseInfo,
    script: DirectHandle<Script>,
    isolate: *mut Isolate,
    parser: *mut Parser,
    mode: StrongAlias<ReportStatisticsModeTag, bool>,
) {
    if *StrongAlias::<ReportStatisticsModeTag, bool>::to_bool_ref(&raw const mode) {
        Parser::UpdateStatistics(parser, isolate, script);
    }
}

pub unsafe fn ParseProgram_MaybeDirectHandle_ScopeInfo(
    info: *mut ParseInfo,
    script: DirectHandle<Script>,
    maybe_outer_scope_info: MaybeDirectHandle<ScopeInfo>,
    isolate: *mut Isolate,
    mode: StrongAlias<ReportStatisticsModeTag, bool>,
) -> bool {
    let _state = rt::scoped(VMState::<2>::new(isolate));
    // Create a character stream for the parser.
    let source = Handle::<String_>::internal_new_T_Isolate_ptr_8d6f3(
        internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
            Script::source(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let mut stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For(isolate, source));
    let _stream = rt::guard(&raw mut stream);
    ParseInfo::set_character_stream(info, unique_ptr_Utf16CharacterStream::new(&raw mut stream));
    rt::local!(parser, Parser);
    Parser::ctor(parser, Isolate::main_thread_local_isolate(isolate), info);
    let _parser = rt::guard(parser);
    // Ok to use Isolate here; this function is only called in the main thread.
    Parser::ParseProgram(parser, isolate, script, info, maybe_outer_scope_info);
    MaybeReportStatistics(info, script, isolate, parser, mode);
    !ParseInfo::literal(info).is_null()
}

pub unsafe fn ParseProgram(
    info: *mut ParseInfo,
    script: DirectHandle<Script>,
    isolate: *mut Isolate,
    mode: StrongAlias<ReportStatisticsModeTag, bool>,
) -> bool {
    ParseProgram_MaybeDirectHandle_ScopeInfo(
        info,
        script,
        MaybeDirectHandle::<ScopeInfo>::new_NullMaybeHandleType(kNullMaybeHandle),
        isolate,
        mode,
    )
}

pub unsafe fn ParseFunction(
    info: *mut ParseInfo,
    shared_info: DirectHandle<SharedFunctionInfo>,
    isolate: *mut Isolate,
    mode: StrongAlias<ReportStatisticsModeTag, bool>,
) -> bool {
    let _state = rt::scoped(VMState::<2>::new(isolate));
    // Create a character stream for the parser.
    let script = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
            SharedFunctionInfo::script(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let source = Handle::<String_>::internal_new_T_Isolate_ptr_8d6f3(
        internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
            Script::source(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let start_pos =
        SharedFunctionInfo::StartPosition(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as u32;
    let end_pos =
        SharedFunctionInfo::EndPosition(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as u32;
    if end_pos > String_::length(source.internal_op_arrow_const_e867b().op_arrow()) {
        Isolate::PushStackTraceAndDie(
            isolate,
            c"shared function end position beyond source length".as_ptr(),
            HeapObject::ptr(script.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                as *mut rt::c_void,
            HeapObject::ptr(source.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject) as *mut rt::c_void,
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
        );
    }
    let mut stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For_i32(
        isolate,
        source,
        start_pos as i32,
        end_pos as i32,
    ));
    let _stream = rt::guard(&raw mut stream);
    ParseInfo::set_character_stream(info, unique_ptr_Utf16CharacterStream::new(&raw mut stream));
    rt::local!(parser, Parser);
    Parser::ctor(parser, Isolate::main_thread_local_isolate(isolate), info);
    let _parser = rt::guard(parser);
    // Ok to use Isolate here; this function is only called in the main thread.
    Parser::ParseFunction(parser, isolate, info, shared_info);
    MaybeReportStatistics(info, script, isolate, parser, mode);
    !ParseInfo::literal(info).is_null()
}

pub unsafe fn ParseAny(
    info: *mut ParseInfo,
    shared_info: DirectHandle<SharedFunctionInfo>,
    isolate: *mut Isolate,
    mode: StrongAlias<ReportStatisticsModeTag, bool>,
) -> bool {
    if (*ParseInfo::flags(info)).is_toplevel() {
        let mut maybe_outer_scope_info = MaybeDirectHandle::<ScopeInfo>::new();
        if SharedFunctionInfo::HasOuterScopeInfo(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            maybe_outer_scope_info = MaybeDirectHandle::<ScopeInfo>::new_T_259::<ScopeInfo>(
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<ScopeInfo>(
                    SharedFunctionInfo::GetOuterScopeInfo(
                        shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    ),
                    isolate,
                ),
            );
        }
        return ParseProgram_MaybeDirectHandle_ScopeInfo(
            info,
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Script>(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                    SharedFunctionInfo::script(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ),
            maybe_outer_scope_info,
            isolate,
            mode,
        );
    }
    ParseFunction(info, shared_info, isolate, mode)
}
