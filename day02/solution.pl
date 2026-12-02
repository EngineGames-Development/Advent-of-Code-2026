#!/usr/bin/env perl
use strict;
use warnings;

my %color_index = (
    r => 0,
    o => 1,
    y => 2,
    g => 3,
    b => 4,
    v => 5,
);

sub solve_part1 {
    my ($program) = @_;
    $program =~ s/\s+//g;

    my $current_pos    = 0;
    my $total_distance = 0;

    for my $char (split //, $program) {
        die "Unknown color: $char\n" unless exists $color_index{$char};
        my $target_pos = $color_index{$char};
        my $step = ($target_pos - $current_pos) % 6;
        $step = 6 if $step == 0;

        $total_distance += $step;
        $current_pos = $target_pos;
    }

    return $total_distance;
}

sub solve_part2 {
    my ($program) = @_;
    $program =~ s/\s+//g;

    my @counts = (0) x 6;
    my $total_instructions = 0;

    for my $char (split //, $program) {
        die "Unknown color: $char\n" unless exists $color_index{$char};
        $counts[$color_index{$char}]++;
        $total_instructions++;
    }

    my $current_pos    = 0;
    my $total_distance = 0;

    for (1 .. $total_instructions) {
        for my $step (reverse 1 .. 6) {
            my $target_pos = ($current_pos + $step) % 6;
            if ($counts[$target_pos] > 0) {
                $counts[$target_pos]--;
                $total_distance += $step;
                $current_pos = $target_pos;
                last;
            }
        }
    }

    return $total_distance;
}

die "Part 1 Test 1 failed" unless solve_part1("obbvb")  == 16;
die "Part 1 Test 2 failed" unless solve_part1("roygbv") == 11;
die "Part 1 Test 3 failed" unless solve_part1("vbgyor") == 30;
die "Part 1 Test 4 failed" unless solve_part1("vvvvvv") == 35;

die "Part 2 Test 1 failed" unless solve_part2("rybryb")             == 32;
die "Part 2 Test 2 failed" unless solve_part2("vrvbvg")             == 33;
die "Part 2 Test 3 failed" unless solve_part2("groovyyoyo")         == 55;
die "Part 2 Test 4 failed" unless solve_part2("roygbvroygbvroygbv") == 103;

open my $fh, '<', 'input.txt' or die "Cannot open input.txt: $!";
my $input = do { local $/; <$fh> };
close $fh;

print "Part 1: ", solve_part1($input), "\n";
print "Part 2: ", solve_part2($input), "\n";
