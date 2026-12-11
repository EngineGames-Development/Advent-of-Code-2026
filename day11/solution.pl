use strict;
use warnings;

my $file = shift // 'input.txt';
open my $fh, '<', $file or die $!;

my @program;
while (my $line = <$fh>) {
    next unless $line =~ /^acc = (?:acc \+ (-?\d+)|(-?\d+) - acc)(?: if acc ([<>]) (-?\d+))?\s*$/;
    push @program, defined $1 ? ['add', $1, $3, $4] : ['sub', $2, $3, $4];
}
close $fh;

sub run {
    my ($acc) = @_;
    for my $ins (@program) {
        my ($kind, $x, $op, $y) = @$ins;
        next if defined $op && ($op eq '<' ? !($acc < $y) : !($acc > $y));
        $acc = $kind eq 'add' ? $acc + $x : $x - $acc;
    }
    return $acc;
}

print "Part 1: ", run(2026), "\n";

my $INF = 2**70;

sub normalize {
    my @events;
    for (@_) {
        my ($lo, $hi, $n) = @$_;
        push @events, [$lo, $n], [$hi + 1, -$n];
    }
    @events = sort { $a->[0] <=> $b->[0] } @events;

    my @out;
    my $count = 0;
    my $i = 0;
    while ($i < @events) {
        my $pos = $events[$i][0];
        $count += $events[$i++][1] while $i < @events && $events[$i][0] == $pos;
        next unless $count > 0 && $i < @events;
        my $end = $events[$i][0] - 1;
        if (@out && $out[-1][1] + 1 == $pos && $out[-1][2] == $count) {
            $out[-1][1] = $end;
        } else {
            push @out, [$pos, $end, $count];
        }
    }
    return @out;
}

sub count_inputs {
    my ($target) = @_;
    my @ranges = ([-$INF, $INF, 1]);

    for my $ins (@program) {
        my ($kind, $x, $op, $y) = @$ins;

        my ($a, $b) = !defined $op ? (-$INF, $INF)
                    : $op eq '<'   ? (-$INF, $y - 1)
                    :                ($y + 1, $INF);

        my @next;
        for (@ranges) {
            my ($lo, $hi, $n) = @$_;
            my $rlo = $lo > $a ? $lo : $a;
            my $rhi = $hi < $b ? $hi : $b;
            if ($rlo > $rhi) {
                push @next, [$lo, $hi, $n];
                next;
            }
            push @next, $kind eq 'add' ? [$rlo + $x, $rhi + $x, $n] : [$x - $rhi, $x - $rlo, $n];
            push @next, [$lo, $rlo - 1, $n] if $lo < $rlo;
            push @next, [$rhi + 1, $hi, $n] if $rhi < $hi;
        }
        @ranges = normalize(@next);
    }

    my $total = 0;
    $total += $_->[2] for grep { $_->[0] <= $target && $target <= $_->[1] } @ranges;
    return $total;
}

print "Part 2: ", count_inputs(2026), "\n";
