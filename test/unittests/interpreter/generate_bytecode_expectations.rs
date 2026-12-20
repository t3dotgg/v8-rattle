// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/generate-bytecode-expectations.cc

use crate::imports::{cerr, cin, cout, strcmp, strncmp};
use crate::include::libplatform::libplatform::{idle_task_support, in_process_stack_dumping, priority_mode};
use crate::include::v8_array_buffer::ArrayBuffer_Allocator;
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams, Isolate_Scope};
use crate::include::v8_local_handle::{
    HandleScope, Local_Message, Local_Value, MaybeLocal_ObjectTemplate, MaybeLocal_Value,
};
use crate::include::v8_message::Message;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_primitive::String__Utf8Value;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::lib::__filesystem::path::{op_shl_i8_char_traits_i8, path};
use crate::lib::__iterator::istreambuf_iterator::istreambuf_iterator_i8;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__vector::vector::vector_string;
use crate::lib::fstream::{ifstream, ofstream};
use crate::lib::ios::{ios, ios_base};
use crate::lib::istream::istream;
use crate::lib::sstream::stringstream;
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8_string_ref, string};
use crate::src::base::logging::V8_Fatal;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Platform_41566, __Cr_unique_ptr_TracingController_f7ec3, unique_ptr_Allocator,
};
use crate::src::copies::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::src::flags::flags::{FlagValue_bool, v8_flags};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::libplatform::default_platform::NewDefaultPlatform;
use crate::test_::common::copies::lib::__vector::vector::vector_path;
use crate::test_::unittests::interpreter::bytecode_expectations_parser::{
    BytecodeExpectationsHeaderOptions, BytecodeExpectationsParser, CollectGoldenFiles,
};
use crate::test_::unittests::interpreter::bytecode_expectations_printer::BytecodeExpectationsPrinter;

pub static kGoldenFilesPath: rt::Global<*const i8> =
    rt::Global::new(c"test/unittests/interpreter/bytecode_expectations/".as_ptr());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProgramOptions {
    pub parsing_failed_: bool,
    pub print_help_: bool,
    pub read_raw_js_snippet_: bool,
    pub read_from_stdin_: bool,
    pub rebaseline_: bool,
    pub check_baseline_: bool,
    pub verbose_: bool,
    pub header_options_: BytecodeExpectationsHeaderOptions,
    pub input_filenames_: vector_path,
    pub output_filename_: string,
}

impl rt::Destroy for ProgramOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProgramOptions) { ProgramOptions::dtor(this) }
}

impl ProgramOptions {
    #[inline]
    pub unsafe fn ctor_ProgramOptions_ref(this: *mut Self, p1: *const Self) {
        (*this).parsing_failed_ = (*p1).parsing_failed_;
        (*this).print_help_ = (*p1).print_help_;
        (*this).read_raw_js_snippet_ = (*p1).read_raw_js_snippet_;
        (*this).read_from_stdin_ = (*p1).read_from_stdin_;
        (*this).rebaseline_ = (*p1).rebaseline_;
        (*this).check_baseline_ = (*p1).check_baseline_;
        (*this).verbose_ = (*p1).verbose_;
        BytecodeExpectationsHeaderOptions::ctor_BytecodeExpectationsHeaderOptions_ref(
            &raw mut (*this).header_options_,
            &raw const (*p1).header_options_,
        );
        vector_path::ctor(&raw mut (*this).input_filenames_, &raw const (*p1).input_filenames_);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).output_filename_, &raw const (*p1).output_filename_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).output_filename_);
        vector_path::dtor(&raw mut (*this).input_filenames_);
        BytecodeExpectationsHeaderOptions::dtor(&raw mut (*this).header_options_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).parsing_failed_ = false;
        (*this).print_help_ = false;
        (*this).read_raw_js_snippet_ = false;
        (*this).read_from_stdin_ = false;
        (*this).rebaseline_ = false;
        (*this).check_baseline_ = false;
        (*this).verbose_ = false;
        BytecodeExpectationsHeaderOptions::ctor(&raw mut (*this).header_options_);
        (*this).input_filenames_ = vector_path::new();
        string::ctor(&raw mut (*this).output_filename_);
    }

    #[inline]
    pub unsafe fn print_help(this: *const Self) -> bool { (*this).print_help_ }

    #[inline]
    pub unsafe fn read_raw_js_snippet(this: *const Self) -> bool { (*this).read_raw_js_snippet_ }

    #[inline]
    pub unsafe fn read_from_stdin(this: *const Self) -> bool { (*this).read_from_stdin_ }

    #[inline]
    pub unsafe fn write_to_stdout(this: *const Self) -> bool {
        string::empty(&raw const (*this).output_filename_) && !(*this).rebaseline_
    }

    #[inline]
    pub unsafe fn rebaseline(this: *const Self) -> bool { (*this).rebaseline_ }

    #[inline]
    pub unsafe fn check_baseline(this: *const Self) -> bool { (*this).check_baseline_ }

    #[inline]
    pub unsafe fn baseline(this: *const Self) -> bool { (*this).rebaseline_ || (*this).check_baseline_ }

    #[inline]
    pub unsafe fn wrap(this: *const Self) -> bool { (*this).header_options_.wrap }

    #[inline]
    pub unsafe fn module(this: *const Self) -> bool { (*this).header_options_.module }

    #[inline]
    pub unsafe fn top_level(this: *const Self) -> bool { (*this).header_options_.top_level }

    #[inline]
    pub unsafe fn verbose(this: *const Self) -> bool { (*this).verbose_ }

    #[inline]
    pub unsafe fn extra_flags(ret: *mut string, this: *const Self) {
        string::__Cr_ctor_string_ref_366d5(ret, &raw const (*this).header_options_.extra_flags);
    }

    #[inline]
    pub unsafe fn suppress_runtime_errors(this: *const Self) -> bool { Self::baseline(this) && !(*this).verbose_ }

    #[inline]
    pub unsafe fn input_filenames(ret: *mut vector_path, this: *const Self) {
        vector_path::ctor(ret, &raw const (*this).input_filenames_);
    }

    #[inline]
    pub unsafe fn output_filename(ret: *mut string, this: *const Self) {
        string::__Cr_ctor_string_ref_366d5(ret, &raw const (*this).output_filename_);
    }

    #[inline]
    pub unsafe fn test_function_name(ret: *mut string, this: *const Self) {
        string::__Cr_ctor_string_ref_366d5(ret, &raw const (*this).header_options_.test_function_name);
    }

    #[inline]
    pub unsafe fn header_options(this: *const Self) -> *const BytecodeExpectationsHeaderOptions {
        &raw const (*this).header_options_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InitializationScope {
    pub platform_: __Cr_unique_ptr_Platform_41566,
    pub allocator_: unique_ptr_Allocator,
    pub isolate_: *mut Isolate,
}

impl rt::Destroy for V8InitializationScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut V8InitializationScope) { V8InitializationScope::dtor(this) }
}

impl V8InitializationScope {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }
}

pub unsafe fn BooleanToString(value: bool) -> *const i8 { if value { c"yes".as_ptr() } else { c"no".as_ptr() } }

impl ProgramOptions {
    // static
    pub unsafe fn FromCommandLine(ret: *mut Self, argc: i32, argv: *mut *mut i8) {
        Self::ctor(ret);
        let _options = rt::guard(ret);
        for i in 1..argc {
            if strcmp(*argv.offset(i as isize), c"--help".as_ptr()) != 0 {
                if strcmp(*argv.offset(i as isize), c"--raw-js".as_ptr()) == 0 {
                    (*ret).read_raw_js_snippet_ = true;
                } else if strcmp(*argv.offset(i as isize), c"--stdin".as_ptr()) == 0 {
                    (*ret).read_from_stdin_ = true;
                } else if strcmp(*argv.offset(i as isize), c"--rebaseline".as_ptr()) == 0 {
                    (*ret).rebaseline_ = true;
                } else if strcmp(*argv.offset(i as isize), c"--check-baseline".as_ptr()) == 0 {
                    (*ret).check_baseline_ = true;
                } else if strcmp(*argv.offset(i as isize), c"--no-wrap".as_ptr()) == 0 {
                    (*ret).header_options_.wrap = false;
                } else if strcmp(*argv.offset(i as isize), c"--module".as_ptr()) == 0 {
                    (*ret).header_options_.module = true;
                } else if strcmp(*argv.offset(i as isize), c"--top-level".as_ptr()) == 0 {
                    (*ret).header_options_.top_level = true;
                } else if strcmp(*argv.offset(i as isize), c"--print-callee".as_ptr()) == 0 {
                    (*ret).header_options_.print_callee = true;
                } else if strcmp(*argv.offset(i as isize), c"--verbose".as_ptr()) == 0 {
                    (*ret).verbose_ = true;
                } else if strncmp(*argv.offset(i as isize), c"--output=".as_ptr(), 9) == 0 {
                    string::op_assign_i8_ptr(&raw mut (*ret).output_filename_, (*argv.offset(i as isize)).add(9));
                } else if strncmp(*argv.offset(i as isize), c"--test-function-name=".as_ptr(), 21) == 0 {
                    string::op_assign_i8_ptr(
                        &raw mut (*ret).header_options_.test_function_name,
                        (*argv.offset(i as isize)).add(21),
                    );
                } else if strncmp(*argv.offset(i as isize), c"--".as_ptr(), 2) != 0 {
                    {
                        rt::temp!(t_1, path);
                        path::ctor_i8_ptr_void(t_1.p(), *argv.offset(i as isize), path::auto_format);
                        vector_path::__Cr_push_back_path_ref_0d3a2(&raw mut (*ret).input_filenames_, t_1.live());
                    }
                } else {
                    V8_Fatal(c"Unknown option: %s".as_ptr(), rt::va!(*argv.offset(i as isize)));
                }
            }
        }
        if Self::rebaseline(ret) && Self::check_baseline(ret) {
            rt::fatal!(V8_Fatal, c"Can't check baseline and rebaseline at the same time.");
        }
        if ((*ret).check_baseline_ || (*ret).rebaseline_) && vector_path::empty(&raw const (*ret).input_filenames_) {
            if (*ret).verbose_ {
                op_shl_char_traits_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(cout.p(), c"Looking for golden files in ".as_ptr()),
                        *kGoldenFilesPath.p(),
                    ),
                    b'\n' as i8,
                );
            }
            {
                rt::temp!(t_2, vector_path);
                CollectGoldenFiles(t_2.p(), *kGoldenFilesPath.p());
                vector_path::op_assign(&raw mut (*ret).input_filenames_, t_2.live())
            };
        }
        _options.forget();
    }

    pub unsafe fn Validate(this: *const Self) -> bool {
        if (*this).parsing_failed_ {
            return false;
        }
        if (*this).print_help_ {
            return true;
        }
        if !(*this).read_from_stdin_ && vector_path::empty(&raw const (*this).input_filenames_) {
            rt::fatal!(V8_Fatal, c"No input file specified.");
        }
        if (*this).read_from_stdin_ && !vector_path::empty(&raw const (*this).input_filenames_) {
            rt::fatal!(V8_Fatal, c"Reading from stdin, but input files supplied.");
        }
        if Self::baseline(this) && (*this).read_raw_js_snippet_ {
            rt::fatal!(V8_Fatal, c"Cannot use --rebaseline or --check-baseline on a raw JS snippet.");
        }
        if Self::baseline(this) && !string::empty(&raw const (*this).output_filename_) {
            rt::fatal!(V8_Fatal, c"Output file cannot be specified together with --rebaseline or --check-baseline.");
        }
        if Self::baseline(this) && (*this).read_from_stdin_ {
            rt::fatal!(V8_Fatal, c"Cannot --rebaseline or --check-baseline when input is --stdin.");
        }
        if vector_path::size(&raw const (*this).input_filenames_) > 1
            && !Self::baseline(this)
            && !Self::read_raw_js_snippet(this)
        {
            rt::fatal!(V8_Fatal, c"Multiple input files, but no --rebaseline, --check-baseline or --raw-js specified.");
        }
        if {
            rt::temp!(t_1, string);
            Self::top_level(this)
                && !string::empty({
                    Self::test_function_name(t_1.p(), this);
                    t_1.live()
                })
        } {
            rt::fatal!(V8_Fatal, c"Test function name specified while processing top level code.");
        }
        if Self::module(this) && (!Self::top_level(this) || Self::wrap(this)) {
            rt::fatal!(V8_Fatal, c"The flag --module currently requires --top-level and --no-wrap.");
        }
        true
    }

    pub unsafe fn UpdateFromHeader(this: *mut Self, parser: *mut BytecodeExpectationsParser) {
        {
            rt::temp!(t_1, BytecodeExpectationsHeaderOptions);
            BytecodeExpectationsParser::ParseHeader(t_1.p(), parser);
            BytecodeExpectationsHeaderOptions::interpreter_op_assign_BytecodeExpectationsHeaderOptions_ref_a922f(
                &raw mut (*this).header_options_,
                t_1.live(),
            )
        };
    }

    pub unsafe fn PrintHeader(this: *const Self, stream: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(stream, c"---".as_ptr()), c"\nwrap: ".as_ptr()),
            BooleanToString((*this).header_options_.wrap),
        );
        if !string::empty(&raw const (*this).header_options_.test_function_name) {
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(stream, c"\ntest function name: ".as_ptr()),
                &raw const (*this).header_options_.test_function_name,
            );
        }
        if (*this).header_options_.module {
            op_shl_char_traits_i8_i8_ptr(stream, c"\nmodule: yes".as_ptr());
        }
        if (*this).header_options_.top_level {
            op_shl_char_traits_i8_i8_ptr(stream, c"\ntop level: yes".as_ptr());
        }
        if (*this).header_options_.print_callee {
            op_shl_char_traits_i8_i8_ptr(stream, c"\nprint callee: yes".as_ptr());
        }
        if !string::empty(&raw const (*this).header_options_.extra_flags) {
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(stream, c"\nextra flags: ".as_ptr()),
                &raw const (*this).header_options_.extra_flags,
            );
        }
        op_shl_char_traits_i8_i8_ptr(stream, c"\n\n".as_ptr());
    }
}

impl V8InitializationScope {
    pub unsafe fn new(exec_path: *const i8) -> Self {
        let mut this = Self {
            platform_: NewDefaultPlatform(
                0,
                idle_task_support::kDisabled,
                in_process_stack_dumping::kDisabled,
                __Cr_unique_ptr_TracingController_f7ec3::new_a289(),
                priority_mode::kDontApply,
            ),
            allocator_: unique_ptr_Allocator::new_default_delete_Allocator_0(),
            isolate_: std::ptr::null_mut::<Isolate>(),
        };
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).enable_lazy_source_positions, false);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).function_context_cells, false);
        // The bytecode expectations printer changes flags; this is not security
        // relevant, allow this.
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).freeze_flags_after_init, false);
        rt::check!(
            V8::InitializeICUDefaultLocation(exec_path, std::ptr::null::<i8>()),
            V8_Fatal,
            c"v8::V8::InitializeICUDefaultLocation(exec_path)"
        );
        V8::InitializeExternalStartupData(exec_path);
        V8::InitializePlatform(this.platform_.get());
        V8::Initialize();
        rt::large!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        unique_ptr_Allocator::reset(&raw mut this.allocator_, ArrayBuffer_Allocator::NewDefaultAllocator());
        (*create_params).array_buffer_allocator = this.allocator_.get();
        this.isolate_ = Isolate::New(create_params);
        this
    }

    pub unsafe fn dtor(this: *mut Self) {
        Isolate::Dispose((*this).isolate_);
        V8::Dispose();
        V8::DisposePlatform();
        unique_ptr_Allocator::dtor(&raw mut (*this).allocator_);
        __Cr_unique_ptr_Platform_41566::dtor(&raw mut (*this).platform_);
    }
}

pub unsafe fn ReadRawJSSnippet(ret: *mut string, stream: *mut istream) {
    rt::large!(body_buffer, stringstream);
    stringstream::ctor(body_buffer);
    let _body_buffer = rt::guard(body_buffer);
    rt::check!(
        !ios::op_lnot(rt::virtual_base_const::<ostream, ios>(
            ostream::op_shl_streambuf_ptr(
                (body_buffer as *mut u8).add(16) as *mut ostream,
                ios::rdbuf(rt::virtual_base::<istream, ios>(stream, -3))
            ),
            -3
        )),
        V8_Fatal,
        c"body_buffer << stream->rdbuf()"
    );
    stringstream::str__const(ret, body_buffer);
}

pub unsafe fn ExtractSnippets(snippet_list: *mut vector_string, parser: *mut BytecodeExpectationsParser) {
    let mut snippet = rt::room!(string);
    string::ctor(&raw mut snippet);
    let _snippet = rt::guard(&raw mut snippet);
    let mut line: i32 = 0;
    while BytecodeExpectationsParser::ReadNextSnippet(parser, &raw mut snippet, &raw mut line) {
        vector_string::__Cr_push_back_string_ref_ccded(snippet_list, &raw const snippet);
    }
}

pub unsafe fn GenerateExpectationsFile(
    stream: *mut ostream,
    snippet_list: *const vector_string,
    platform: *const V8InitializationScope,
    options: *const ProgramOptions,
) {
    rt::large!(save_flags, SaveFlags);
    SaveFlags::ctor(save_flags);
    let _save_flags = rt::guard(save_flags);
    let _isolate_scope = rt::scoped(Isolate_Scope::new(V8InitializationScope::isolate(platform)));
    let _handle_scope = rt::scoped(HandleScope::new(V8InitializationScope::isolate(platform)));
    let context = Context::New(
        V8InitializationScope::isolate(platform),
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal_ObjectTemplate::new(),
        MaybeLocal_Value::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    let mut context_scope = rt::room!(Context_Scope);
    Context_Scope::ctor(&raw mut context_scope, context);
    let _context_scope = rt::guard(&raw mut context_scope);
    if {
        rt::temp!(t_1, string);
        ProgramOptions::extra_flags(t_1.p(), options);
        !string::empty(t_1.live())
    } {
        {
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            ProgramOptions::extra_flags(t_2.p(), options);
            V8::SetFlagsFromString_usize(
                string::c_str(t_2.live()),
                string::length({
                    ProgramOptions::extra_flags(t_3.p(), options);
                    t_3.live()
                }),
            );
        }
    }
    let mut printer = rt::room!(BytecodeExpectationsPrinter);
    BytecodeExpectationsPrinter::ctor(&raw mut printer, V8InitializationScope::isolate(platform));
    let _printer = rt::guard(&raw mut printer);
    BytecodeExpectationsPrinter::set_options(&raw mut printer, ProgramOptions::header_options(options));
    op_shl_char_traits_i8_i8_ptr(stream, c"#\n# Autogenerated by generate-bytecode-expectations.\n#\n\n".as_ptr());
    ProgramOptions::PrintHeader(options, stream);
    for snippet in rt::each(
        vector_string::__Cr_begin_const_912fb(snippet_list).__i_,
        vector_string::__Cr_end_const_a4519(snippet_list).__i_,
    ) {
        ostream::__Cr_op_shl_fn_54236(
            op_shl_char_traits_i8_i8_ptr(stream, c"---".as_ptr()),
            Some(endl_i8_char_traits_i8),
        );
        BytecodeExpectationsPrinter::PrintExpectation(&raw const printer, stream, snippet);
    }
}

pub unsafe fn WriteExpectationsFile(
    snippet_list: *const vector_string,
    platform: *const V8InitializationScope,
    options: *const ProgramOptions,
    output_filename: *const path,
) -> bool {
    rt::large!(output_file_handle, ofstream);
    ofstream::ctor(output_file_handle);
    let _output_file_handle = rt::guard(output_file_handle);
    if !ProgramOptions::write_to_stdout(options) {
        ofstream::open_path_ref(output_file_handle, output_filename, ios_base::binary);
        if !ofstream::is_open(output_file_handle) {
            V8_Fatal(c"Could not open %s for writing.".as_ptr(), rt::va!(path::c_str(output_filename)));
        }
    }
    let output_stream: *mut ostream =
        if ProgramOptions::write_to_stdout(options) { cout.p() } else { output_file_handle as *mut ostream };
    GenerateExpectationsFile(output_stream, snippet_list, platform, options);
    true
}

pub unsafe fn WriteExpectationsToString(
    ret: *mut string,
    snippet_list: *const vector_string,
    platform: *const V8InitializationScope,
    options: *const ProgramOptions,
) {
    rt::large!(output_string, stringstream);
    stringstream::ctor(output_string);
    let _output_string = rt::guard(output_string);
    GenerateExpectationsFile((output_string as *mut u8).add(16) as *mut ostream, snippet_list, platform, options);
    stringstream::str__const(ret, output_string);
}

pub unsafe fn PrintMessage(message: Local_Message, p2: Local_Value) {
    {
        rt::temp!(t_1, String__Utf8Value);
        op_shl_char_traits_i8(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(cerr.p(), c"INFO: ".as_ptr()),
                String__Utf8Value::op_deref({
                    String__Utf8Value::ctor(
                        t_1.p(),
                        Isolate::GetCurrent(),
                        Local_Value::new_String_(Message::Get(Local_Message::op_arrow(&raw const message))),
                    );
                    t_1.live()
                }),
            ),
            b'\n' as i8,
        )
    };
}

pub unsafe fn PrintMessage_plain(p0: usize, p1: usize) { PrintMessage(rt::same_bytes(p0), rt::same_bytes(p1)) }

pub unsafe fn DiscardMessage_plain(p0: usize, p1: usize) { DiscardMessage(rt::same_bytes(p0), rt::same_bytes(p1)) }

pub unsafe fn DiscardMessage(p1: Local_Message, p2: Local_Value) {}

pub unsafe fn PrintUsage(exec_path: *const i8) {
    op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(cerr.p(), c"\nUsage: ".as_ptr()), exec_path), c" [OPTIONS]... [INPUT FILES]...\n\nOptions:\n  --help        Print this help message.\n  --verbose     Emit messages about the progress of the tool.\n  --raw-js      Read raw JavaScript, instead of the output format.\n  --stdin       Read from standard input instead of file.\n  --rebaseline  Rebaseline input snippet file.\n  --check-baseline   Checks the current baseline is valid.\n  --no-wrap     Do not wrap the snippet in a function.\n  --print-callee     Print bytecode of callee, function should return arguments.callee.\n  --module      Compile as JavaScript module.\n  --test-function-name=foo  Specify the name of the test function.\n  --top-level   Process top level code, not the top-level function.\n  --output=file.name\n      Specify the output file. If not specified, output goes to stdout.\n  --pool-type=(number|string|mixed)\n      Specify the type of the entries in the constant pool (default: mixed).\n\nWhen using --rebaseline or --check-baseline, flags --no-wrap,\n--test-function-name and --pool-type will be overridden by the\noptions specified in the input file header.\n\nEach raw JavaScript file is interpreted as a single snippet.\n\nThis tool is intended as a help in writing tests.\nPlease, DO NOT blindly copy and paste the output into the test suite.\n".as_ptr());
}

pub unsafe fn CheckBaselineExpectations(
    input_filename: *const path,
    snippet_list: *const vector_string,
    platform: *const V8InitializationScope,
    options: *const ProgramOptions,
) -> bool {
    let mut actual = rt::room!(string);
    WriteExpectationsToString(&raw mut actual, snippet_list, platform, options);
    let _actual = rt::guard(&raw mut actual);
    rt::large!(input_stream, ifstream);
    ifstream::ctor_path_void(input_stream, input_filename, ios_base::in_);
    let _input_stream = rt::guard(input_stream);
    if !ifstream::is_open(input_stream) {
        V8_Fatal(c"Could not open %s for reading.".as_ptr(), rt::va!(path::c_str(input_filename)));
    }
    let mut check_failed: bool = false;
    let mut expected = rt::room!(string);
    string::ctor_istreambuf_iterator_i8_0(
        &raw mut expected,
        istreambuf_iterator_i8::__Cr_new_istream_ref_f909f(input_stream as *mut istream),
        istreambuf_iterator_i8::__Cr_new_50368(),
        rt::zeroed!(allocator_i8),
    );
    let _expected = rt::guard(&raw mut expected);
    if !op_eq_i8_char_traits_i8_allocator_i8_string_ref(&raw const expected, &raw const actual) {
        op_shl_i8_char_traits_i8(op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Mismatch: ".as_ptr()), input_filename);
        check_failed = true;
        if string::size(&raw const expected) != string::size(&raw const actual) {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_usize(
                            op_shl_char_traits_i8_i8_ptr(cerr.p(), c"  Expected size (".as_ptr()),
                            string::size(&raw const expected),
                        ),
                        c") != actual size (".as_ptr(),
                    ),
                    string::size(&raw const actual),
                ),
                c")".as_ptr(),
            );
        }
        let mut line: i32 = 1;
        let mut i: usize = 0;
        while i < string::size(&raw const expected).min(string::size(&raw const actual)) {
            if *string::op_index(&raw mut expected, i) != *string::op_index(&raw mut actual, i) {
                // Find the start of the line that has the mismatch carefully
                // handling the case where it's the first line that mismatches.
                let mut start: usize = if *string::op_index(&raw mut expected, i) as u8 != b'\n' {
                    string::rfind_i8_ptr_usize_const(&raw const expected, c"\n".as_ptr(), i)
                } else {
                    string::rfind_i8_ptr_usize_const(&raw const actual, c"\n".as_ptr(), i)
                };
                if start == usize::MAX {
                    start = 0;
                } else {
                    start = start.wrapping_add(1);
                }
                // If there is no new line, then these two lines will consume the
                // remaining characters in the string, because npos - start will
                // always be longer than the string itself.
                let mut expected_line = rt::room!(string);
                string::substr(
                    &raw mut expected_line,
                    &raw const expected,
                    start,
                    string::find_i8_ptr_usize_const(&raw const expected, c"\n".as_ptr(), i).wrapping_sub(start),
                );
                let _expected_line = rt::guard(&raw mut expected_line);
                let mut actual_line = rt::room!(string);
                string::substr(
                    &raw mut actual_line,
                    &raw const actual,
                    start,
                    string::find_i8_ptr_usize_const(&raw const actual, c"\n".as_ptr(), i).wrapping_sub(start),
                );
                let _actual_line = rt::guard(&raw mut actual_line);
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(cerr.p(), c"  First mismatch on line ".as_ptr()),
                        line,
                    ),
                    c")".as_ptr(),
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(cerr.p(), c"    Expected : '".as_ptr()),
                        &raw const expected_line,
                    ),
                    c"'".as_ptr(),
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(cerr.p(), c"    Actual   : '".as_ptr()),
                        &raw const actual_line,
                    ),
                    c"'".as_ptr(),
                );
                break;
            }
            if *string::op_index(&raw mut expected, i) as u8 == b'\n' {
                line = line.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    check_failed
}

pub unsafe fn main_(argc: i32, argv: *mut *mut i8) -> i32 {
    let mut options = rt::room!(ProgramOptions);
    ProgramOptions::FromCommandLine(&raw mut options, argc, argv);
    let _options = rt::guard(&raw mut options);
    if !ProgramOptions::Validate(&raw const options) || ProgramOptions::print_help(&raw const options) {
        PrintUsage(*argv.add(0));
        return if ProgramOptions::print_help(&raw const options) { 0 } else { 1 };
    }
    let mut platform = V8InitializationScope::new(*argv.add(0));
    let _platform = rt::guard(&raw mut platform);
    {
        let _isolate_scope = rt::scoped(Isolate_Scope::new(V8InitializationScope::isolate(&raw const platform)));
        Isolate::AddMessageListener(
            V8InitializationScope::isolate(&raw const platform),
            if ProgramOptions::suppress_runtime_errors(&raw const options) {
                Some(DiscardMessage_plain)
            } else {
                Some(PrintMessage_plain)
            },
            Local_Value::new(),
        );
    }
    let mut snippet_list = vector_string::__Cr_new_5aa64();
    let _snippet_list = rt::guard(&raw mut snippet_list);
    if ProgramOptions::read_from_stdin(&raw const options) {
        if ProgramOptions::read_raw_js_snippet(&raw const options) {
            {
                rt::temp!(t_1, string);
                ReadRawJSSnippet(t_1.p(), cin.p());
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut snippet_list, t_1.live());
            }
        } else {
            let mut parser = BytecodeExpectationsParser::new(cin.p());
            ExtractSnippets(&raw mut snippet_list, &raw mut parser);
        }
    } else {
        let mut check_failed: bool = false;
        {
            let mut range_1 = rt::room!(vector_path);
            ProgramOptions::input_filenames(&raw mut range_1, &raw const options);
            let ___range2 = rt::guard(&raw mut range_1);
            for input_filename in
                rt::each(vector_path::begin(&raw mut range_1).__i_, vector_path::end(&raw mut range_1).__i_)
            {
                if ProgramOptions::verbose(&raw const options) {
                    op_shl_char_traits_i8(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Processing ".as_ptr()),
                            input_filename,
                        ),
                        b'\n' as i8,
                    );
                }
                rt::large!(input_stream, ifstream);
                ifstream::ctor_path_void(input_stream, input_filename, ios_base::in_);
                let _input_stream = rt::guard(input_stream);
                if !ifstream::is_open(input_stream) {
                    V8_Fatal(c"Could not open %s for reading.".as_ptr(), rt::va!(path::c_str(input_filename)));
                }
                let mut parser = BytecodeExpectationsParser::new(input_stream as *mut istream);
                let mut updated_options = rt::room!(ProgramOptions);
                ProgramOptions::ctor_ProgramOptions_ref(&raw mut updated_options, &raw const options);
                let _updated_options = rt::guard(&raw mut updated_options);
                if ProgramOptions::baseline(&raw const options) {
                    ProgramOptions::UpdateFromHeader(&raw mut updated_options, &raw mut parser);
                    rt::check!(
                        ProgramOptions::Validate(&raw const updated_options),
                        V8_Fatal,
                        c"updated_options.Validate()"
                    );
                }
                if ProgramOptions::read_raw_js_snippet(&raw const options) {
                    {
                        rt::temp!(t_2, string);
                        ReadRawJSSnippet(t_2.p(), input_stream as *mut istream);
                        vector_string::__Cr_push_back_string_ref_206d1(&raw mut snippet_list, t_2.live());
                    }
                } else {
                    ExtractSnippets(&raw mut snippet_list, &raw mut parser);
                }
                ifstream::close(input_stream);
                if ProgramOptions::rebaseline(&raw const options) {
                    if !WriteExpectationsFile(
                        &raw const snippet_list,
                        &raw const platform,
                        &raw const updated_options,
                        input_filename,
                    ) {
                        return 3;
                    }
                } else if ProgramOptions::check_baseline(&raw const options) {
                    check_failed |= CheckBaselineExpectations(
                        input_filename,
                        &raw const snippet_list,
                        &raw const platform,
                        &raw const updated_options,
                    );
                }
                if ProgramOptions::baseline(&raw const options) {
                    vector_string::__Cr_clear_1091c(&raw mut snippet_list);
                }
            }
        }
        if check_failed {
            return 4;
        }
    }
    if !ProgramOptions::baseline(&raw const options) {
        if {
            rt::temp!(t_4, string);
            rt::temp!(t_3, path);
            path::ctor_string_ref(
                t_3.p(),
                {
                    ProgramOptions::output_filename(t_4.p(), &raw const options);
                    t_4.live()
                },
                path::auto_format,
            );
            !WriteExpectationsFile(&raw const snippet_list, &raw const platform, &raw const options, t_3.live())
        } {
            return 3;
        }
    }
    0
}
