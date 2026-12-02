#!/usr/bin/env perl
use strict;
use warnings;
use bigint;
use List::Util qw(product);

sub solve {
    my ($input) = @_;
    my %counts;

    for my $line (split /\R/, $input) {
        $line =~ s/^\s+|\s+$//g;
        next if $line eq '';
        
        die "Invalid number in input: '$line'\n" unless $line =~ /^\d+$/;
        $counts{$line}++;
    }

    my @sorted_ids = sort { $counts{$b} <=> $counts{$a} } keys %counts;

    my @top_3    = @sorted_ids[0 .. ($#sorted_ids < 2 ? $#sorted_ids : 2)];
    my @bottom_3 = (reverse @sorted_ids)[0 .. ($#sorted_ids < 2 ? $#sorted_ids : 2)];

    my $part_1 = product(@top_3)    // 1;
    my $part_2 = product(@bottom_3) // 1;

    return ($part_1, $part_2);
}

sub main {
    my $input = do {
        local $/ = undef;
        open my $fh, '<', 'input.txt' or die "Could not open input.txt: $!";
        <$fh>;
    };

    my ($part_1, $part_2) = solve($input);
    print "Part 1: $part_1\n";
    print "Part 2: $part_2\n";
}

main();
