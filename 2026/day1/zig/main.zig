const std = @import("std");

pub fn main(init: std.process.Init) !void {
    var alloc = init.arena.allocator();

    const numbers = try std.Io.Dir.cwd().readFileAlloc(init.io, "../input.txt", alloc, .unlimited);
    defer alloc.free(numbers);

    var map: std.AutoHashMap(u64, u64) = .init(alloc);
    defer map.deinit();

    var file_it = std.mem.tokenizeAny(u8, numbers, "\r\n");
    while (file_it.next()) |line| {
        const number = try std.fmt.parseInt(u64, line, 10);
        const result = try map.getOrPut(number);
        if (result.found_existing) {
            result.value_ptr.* += 1;
        } else {
            result.value_ptr.* = 1;
        }
    }

    const Entry = struct { number: u64, count: u64 };
    var top: [3]Entry = undefined;
    var top_len: usize = 0;
    var bottom: [3]Entry = undefined;
    var bottom_len: usize = 0;

    var map_it = map.iterator();
    while (map_it.next()) |entry| {
        const candidat: Entry = .{ .number = entry.key_ptr.*, .count = entry.value_ptr.* };

        var top_pos = top_len;
        while (top_pos > 0 and top[top_pos - 1].count < candidat.count) : (top_pos -= 1) {}

        if (top_pos < 3) {
            var idx: usize = @min(top_len, 2);
            while (idx > top_pos) : (idx -= 1) {
                top[idx] = top[idx - 1];
            }
            top[idx] = candidat;
            if (top_len < 3) {
                top_len += 1;
            }
        }

        var bottom_pos = bottom_len;
        while (bottom_pos > 0 and bottom[bottom_pos - 1].count > candidat.count) : (bottom_pos -= 1) {}
        if (bottom_pos < 3) {
            var idx: usize = @min(bottom_len, 2);
            while (idx > bottom_pos) : (idx -= 1) {
                bottom[idx] = bottom[idx - 1];
            }
            bottom[idx] = candidat;
            if (bottom_len < 3) {
                bottom_len += 1;
            }
        }
    }

    var result1: u64 = 1;
    var result2: u64 = 1;
    for (top[0..top_len], bottom[0..bottom_len]) |entry1, entry2| {
        result1 *= entry1.number;
        result2 *= entry2.number;
    }

    var stdout_file_writer: std.Io.File.Writer = .init(.stdout(), init.io, &.{});
    var stdout_writer = &stdout_file_writer.interface;
    try stdout_writer.print("Multiplying the 3 ID's that appear most often we get: {d}\n", .{result1});
    try stdout_writer.print("Multiplying the 3 ID's that appear less often we get: {d}\n", .{result2});

    return;
}
