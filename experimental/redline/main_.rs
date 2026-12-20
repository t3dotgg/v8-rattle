// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/main.cc

use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::log::{LogLevel, log, set_log_level};
use crate::experimental::redline::commands::amplify_command::AMPLIFY_COMMAND;
use crate::experimental::redline::commands::command::{Command, EXIT_OK, EXIT_USAGE};
use crate::experimental::redline::commands::exec_command::EXEC_COMMAND;
use crate::experimental::redline::commands::fuzz_command::FUZZ_COMMAND;
use crate::experimental::redline::commands::minimize_command::MINIMIZE_COMMAND;
use crate::experimental::redline::commands::mutate_command::{AUDIT_COMMAND, MUTATE_COMMAND};
use crate::experimental::redline::commands::parse_command::PARSE_COMMAND;
use crate::experimental::redline::commands::replay_command::REPLAY_COMMAND;
use crate::experimental::redline::commands::roundtrip_command::ROUNDTRIP_COMMAND;
use crate::experimental::redline::commands::selftest_command::SELFTEST_COMMAND;
use crate::experimental::redline::commands::shell_command::SHELL_COMMAND;
use crate::imports::{stderr, strcmp};
use crate::lib::memory::allocator;
use crate::lib::string::{eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;

// redline: a coverage-guided JavaScript fuzzer for d8.
//
//   redline <command> [--flags] [args]
//
// Run "redline help" for the list of commands and "redline help <command>"
// for the flags of one command.

pub static LOG: rt::Const<*const i8> = rt::Const::new(c"redline".as_ptr());

pub static GLOBAL_FLAGS_HELP: rt::Const<[i8; 625]> = rt::Const::new(rt::chars(b"global flags:\n  --log-level=verbose|info|warning|error   (default info)\n  --verbose                                 same as --log-level=verbose\n\ntarget flags (commands that run d8):\n  --d8=PATH                   the instrumented d8 (or $REDLINE_D8)\n  --d8-args=\"--a --b\"         replace the default d8 flags\n  --d8-extra-args=\"--c\"       append to the d8 flags\n  --d8-env=K=V,K2=V2          extra environment variables for d8\n  --timeout-ms=N              per-execution timeout (default 1000)\n  --max-execs-before-respawn=N  respawn d8 after N executions (1000)\n  --no-capture-output         do not capture d8 stdout/stderr\n"));

pub static VERSION_COMMAND: rt::Const<Command> = rt::Const::new(Command {
    name: c"version".as_ptr(),
    summary: c"Print the V8 version this binary was built from".as_ptr(),
    usage: c"usage: redline version\n".as_ptr(),
    run: Some(run_version),
});

pub static HELP_COMMAND: rt::Const<Command> = rt::Const::new(Command {
    name: c"help".as_ptr(),
    summary: c"Show help for a command".as_ptr(),
    usage: c"usage: redline help [command]\n".as_ptr(),
    run: Some(run_help),
});

pub static COMMANDS: rt::Const<[*const Command; 13]> = rt::Const::new([
    FUZZ_COMMAND.p(),
    SHELL_COMMAND.p(),
    MUTATE_COMMAND.p(),
    AUDIT_COMMAND.p(),
    MINIMIZE_COMMAND.p(),
    AMPLIFY_COMMAND.p(),
    EXEC_COMMAND.p(),
    REPLAY_COMMAND.p(),
    PARSE_COMMAND.p(),
    ROUNDTRIP_COMMAND.p(),
    SELFTEST_COMMAND.p(),
    VERSION_COMMAND.p(),
    HELP_COMMAND.p(),
]);

pub unsafe fn find_command(name: *const string) -> *const Command {
    for command in rt::values_in(COMMANDS.p()) {
        if eq_str(name, (*command).name) {
            return command;
        }
    }
    std::ptr::null::<Command>()
}

pub unsafe fn print_command_list() {
    rt::printf(c"usage: redline <command> [flags] [args]\n\ncommands:\n".as_ptr(), rt::va!());
    for command in rt::values_in(COMMANDS.p()) {
        rt::printf(c"  %-10s %s\n".as_ptr(), rt::va!((*command).name, (*command).summary));
    }
    rt::printf(c"\n%s".as_ptr(), rt::va!(GLOBAL_FLAGS_HELP.p() as *const i8));
}

pub unsafe fn run_version(p1: *const Flags) -> i32 {
    rt::printf(c"redline (V8 %s)\n".as_ptr(), rt::va!(c"15.9.128.73".as_ptr()));
    EXIT_OK
}

pub unsafe fn run_help(flags: *const Flags) -> i32 {
    if vector::<string, allocator<string>>::empty(Flags::positional(flags)) {
        print_command_list();
        return EXIT_OK;
    }
    let command = find_command(vector::<string, allocator<string>>::index(Flags::positional(flags), 0));
    if command.is_null() {
        rt::fprintf(
            *stderr.p(),
            c"Unknown command '%s'\n".as_ptr(),
            rt::va!(string::c_str(vector::<string, allocator<string>>::index(Flags::positional(flags), 0))),
        );
        print_command_list();
        return EXIT_USAGE;
    }
    rt::printf(c"%s\n%s".as_ptr(), rt::va!((*command).usage, GLOBAL_FLAGS_HELP.p() as *const i8));
    EXIT_OK
}

pub unsafe fn apply_global_flags(flags: *const Flags) -> bool {
    rt::object!(
        string,
        level_ = Flags::get_string(
            flags,
            string_view::of(c"log-level"),
            &mut rt::scoped(string::with_s(c"info".as_ptr(), rt::zeroed!(allocator<i8>))).0
        )
    );
    if Flags::get_bool(flags, string_view::of(c"verbose"), false) {
        string::assign_str_2(level_, c"verbose".as_ptr());
    }
    if eq_str(level_, c"verbose".as_ptr()) {
        set_log_level(LogLevel::Verbose);
    } else if eq_str(level_, c"info".as_ptr()) {
        set_log_level(LogLevel::Info);
    } else if eq_str(level_, c"warning".as_ptr()) {
        set_log_level(LogLevel::Warning);
    } else if eq_str(level_, c"error".as_ptr()) {
        set_log_level(LogLevel::Error);
    } else {
        rt::fprintf(*stderr.p(), c"Unknown --log-level=%s\n".as_ptr(), rt::va!(string::c_str(level_)));
        return false;
    }
    true
}

pub unsafe fn main_(argc: i32, argv: *const *const i8) -> i32 {
    if argc < 2 || strcmp(*argv.add(1), c"--help".as_ptr()) == 0 || strcmp(*argv.add(1), c"-h".as_ptr()) == 0 {
        print_command_list();
        return if argc < 2 { EXIT_USAGE } else { EXIT_OK };
    }
    let command = find_command(&rt::scoped(string::with_s(*argv.add(1), rt::zeroed!(allocator<i8>))).0);
    if command.is_null() {
        rt::fprintf(*stderr.p(), c"Unknown command '%s'\n\n".as_ptr(), rt::va!(*argv.add(1)));
        print_command_list();
        return EXIT_USAGE;
    }
    rt::object!(flags = Flags::parse(argc, argv, 2));
    if Flags::get_bool(flags, string_view::of(c"help"), false) {
        rt::printf(c"%s\n%s".as_ptr(), rt::va!((*command).usage, GLOBAL_FLAGS_HELP.p() as *const i8));
        return EXIT_OK;
    }
    if !apply_global_flags(flags) {
        return EXIT_USAGE;
    }
    let result: i32 = rt::known((*command).run)(flags);
    // A command that stopped early on an error has not read its remaining
    // flags; reporting those as typos would only bury the real error.
    if result == EXIT_OK {
        {
            rt::object!(vector<string, allocator<string>>, range = Flags::unused_flags(flags));
            for unused in rt::each(
                vector::<string, allocator<string>>::begin_mut(range).__i,
                vector::<string, allocator<string>>::end_mut(range).__i,
            ) {
                log(
                    LogLevel::Warning,
                    *LOG.p(),
                    c"Flag --%s is not used by '%s' (typo?)".as_ptr(),
                    rt::va!(string::c_str(unused), (*command).name),
                );
            }
        }
    }
    result
}

pub unsafe fn main_i8(argc: i32, argv: *mut *mut i8) -> i32 { main_(argc, argv as *const *const i8) }
