use strict;
use warnings;

my $file = shift // 'input.txt';
open my $fh, '<', $file or die $!;
my $input = do { local $/; <$fh> };
close $fh;

# Shortest distance from $start to every cell, ignoring other robots
sub bfs {
    my ($open, $w, $start) = @_;
    my @dist = (undef) x @$open;
    $dist[$start] = 0;
    my @queue = ($start);
    while (@queue) {
        my $i = shift @queue;
        for my $j ($i - $w, $i + $w, $i - 1, $i + 1) {
            next if !$open->[$j] || defined $dist[$j];
            $dist[$j] = $dist[$i] + 1;
            push @queue, $j;
        }
    }
    return \@dist;
}

# All orderings of 0..n-1 (regions only have a handful of robots)
sub permutations {
    my ($n) = @_;
    return ([]) if $n == 0;
    my @out;
    for my $p (permutations($n - 1)) {
        for my $k (0 .. $n - 1) {
            my @q = @$p;
            splice @q, $k, 0, $n - 1;
            push @out, \@q;
        }
    }
    return @out;
}

# Fewest moves to bring the robots into separate shelters (robots block
# each other). A* over the positions of all robots together; the estimate
# is the best assignment of robots to shelters if they could pass through
# each other, which never overestimates.
sub solve {
    my ($open, $w, $robots, $shelters) = @_;
    my @to_shelter = map { bfs($open, $w, $_) } @$shelters;
    my @perms = permutations(scalar @$robots);

    my $estimate = sub {
        my @pos = @_;
        my $min;
        for my $p (@perms) {
            my $sum = 0;
            $sum += $to_shelter[ $p->[$_] ][ $pos[$_] ] // 1e9 for 0 .. $#pos;
            $min = $sum if !defined $min || $sum < $min;
        }
        return $min;
    };

    # Robots are identical, so a state is the sorted list of their positions.
    my @start = sort { $a <=> $b } @$robots;
    my %best = (join(',', @start) => 0);

    # Moves cost 1, so the open list can be a list of buckets per f value.
    my @bucket;
    push @{ $bucket[ $estimate->(@start) ] }, [0, @start];

    for (my $f = 0; $f < @bucket; $f++) {
        while (my $item = pop @{ $bucket[$f] || [] }) {
            my ($g, @pos) = @$item;
            next if $best{ join ',', @pos } < $g;
            return $g if $estimate->(@pos) == 0;

            my %taken = map { $_ => 1 } @pos;
            for my $r (0 .. $#pos) {
                my $i = $pos[$r];
                for my $j ($i - $w, $i + $w, $i - 1, $i + 1) {
                    next if !$open->[$j] || $taken{$j};
                    my @next = @pos;
                    $next[$r] = $j;
                    @next = sort { $a <=> $b } @next;
                    my $key = join ',', @next;
                    next if exists $best{$key} && $best{$key} <= $g + 1;
                    $best{$key} = $g + 1;
                    push @{ $bucket[ $g + 1 + $estimate->(@next) ] }, [$g + 1, @next];
                }
            }
        }
    }
    die "no solution\n";
}

# Part 2 (broadcast mode): every instruction moves all robots of a region at
# once. Robots that are furthest along the direction move first, so one robot
# can follow right behind another. Returns the new sorted positions.
sub broadcast {
    my ($open, $d, @pos) = @_;
    my $sign = $d <=> 0;
    my @order = sort { $pos[$b] * $sign <=> $pos[$a] * $sign } 0 .. $#pos;
    my %taken = map { $_ => 1 } @pos;
    for my $r (@order) {
        my $j = $pos[$r] + $d;
        next if !$open->[$j] || $taken{$j};
        delete $taken{ $pos[$r] };
        $taken{$j} = 1;
        $pos[$r] = $j;
    }
    return sort { $a <=> $b } @pos;
}

# A* over the positions of all robots. One instruction moves each robot at
# most one step, so "the robot furthest from any shelter" is a lower bound.
sub solve_broadcast {
    my ($open, $w, $robots, $shelters) = @_;

    my @dist = (undef) x @$open;
    $dist[$_] = 0 for @$shelters;
    my @queue = @$shelters;
    while (@queue) {
        my $i = shift @queue;
        for my $j ($i - $w, $i + $w, $i - 1, $i + 1) {
            next if !$open->[$j] || defined $dist[$j];
            $dist[$j] = $dist[$i] + 1;
            push @queue, $j;
        }
    }

    my $estimate = sub {
        my $max = 0;
        for (@_) { $max = $dist[$_] if $dist[$_] > $max }
        return $max;
    };

    my @start = sort { $a <=> $b } @$robots;
    my %best = (join(',', @start) => 0);
    my @bucket;
    push @{ $bucket[ $estimate->(@start) ] }, [0, @start];

    for (my $f = 0; $f < @bucket; $f++) {
        while (my $item = pop @{ $bucket[$f] || [] }) {
            my ($g, @pos) = @$item;
            next if $best{ join ',', @pos } < $g;
            # Every robot stands on a shelter (and never two on one cell).
            return $g if $estimate->(@pos) == 0;

            for my $d (-$w, $w, -1, 1) {
                my @next = broadcast($open, $d, @pos);
                my $key = join ',', @next;
                next if exists $best{$key} && $best{$key} <= $g + 1;
                $best{$key} = $g + 1;
                push @{ $bucket[ $g + 1 + $estimate->(@next) ] }, [$g + 1, @next];
            }
        }
    }
    die "no solution\n";
}

my $product = 1;
my $product2 = 1;
for my $block (split /\n\s*\n/, $input) {
    my @lines = grep { length } map { s/\s+$//r } split /\n/, $block;
    next unless @lines;
    my $w = length $lines[0];
    my @cells = map { split // } @lines;
    my @open  = map { $_ ne '#' ? 1 : 0 } @cells;

    # Areas that are not connected to each other can be solved separately.
    my @seen;
    my $total = 0;
    for my $i (0 .. $#cells) {
        next if !$open[$i] || $seen[$i];
        my $dist = bfs(\@open, $w, $i);
        my @members = grep { defined $dist->[$_] } 0 .. $#cells;
        $seen[$_] = 1 for @members;
        my @robots   = grep { $cells[$_] eq '@' } @members;
        my @shelters = grep { $cells[$_] eq 'S' } @members;
        $total += solve(\@open, $w, \@robots, \@shelters) if @robots;
    }
    $product *= $total;

    my @robots   = grep { $cells[$_] eq '@' } 0 .. $#cells;
    my @shelters = grep { $cells[$_] eq 'S' } 0 .. $#cells;
    $product2 *= solve_broadcast(\@open, $w, \@robots, \@shelters);
}

print "Part 1: $product\n";
print "Part 2: $product2\n";
