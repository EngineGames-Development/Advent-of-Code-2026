use strict;
use warnings;
no warnings 'recursion';

my ($U, $R, $D, $L) = (1, 2, 4, 8);
my @dirs = ([-1, 0, $U, $D], [0, 1, $R, $L], [1, 0, $D, $U], [0, -1, $L, $R]);

my %shape = ('|' => $U | $D, '-' => $L | $R, 'F' => $D | $R,
             '7' => $D | $L, 'L' => $U | $R, 'J' => $U | $L);
my %cost  = ('|' => 2, '-' => 3, 'F' => 5, '7' => 7, 'L' => 11, 'J' => 13);
my @shapes = sort keys %shape;

my $file = shift // 'input.txt';
open my $fh, '<', $file or die $!;
my @grid = grep { length } map { s/\s+$//r } <$fh>;
close $fh;

my $h = @grid;
my $w = length $grid[0];

my @cand;
for my $r (0 .. $h - 1) {
    for my $c (0 .. $w - 1) {
        my $ch = substr($grid[$r], $c, 1);
        $cand[$r][$c] = $ch eq '#' ? undef
                      : $ch eq '.' ? { map { $_ => 1 } @shapes }
                      :              { $ch => 1 };
    }
}

my $changed = 1;
while ($changed) {
    $changed = 0;

    for my $r (0 .. $h - 1) {
        for my $c (0 .. $w - 1) {
            my $set = $cand[$r][$c] or next;

            for my $d (@dirs) {
                my ($dr, $dc, $bit, $back) = @$d;
                my ($nr, $nc) = ($r + $dr, $c + $dc);

                my %ok;
                if ($nr < 0 || $nc < 0 || $nr >= $h || $nc >= $w || !$cand[$nr][$nc]) {
                    %ok = (0 => 1);
                } else {
                    $ok{ ($shape{$_} & $back) ? 1 : 0 } = 1 for keys %{ $cand[$nr][$nc] };
                }

                for my $s (keys %$set) {
                    next if $ok{ ($shape{$s} & $bit) ? 1 : 0 };
                    delete $set->{$s};
                    $changed = 1;
                }
            }
        }
    }
}

my $total = 0;
for my $r (0 .. $h - 1) {
    for my $c (0 .. $w - 1) {
        my $set = $cand[$r][$c] or next;
        my @left = keys %$set;
        next unless @left == 1;
        $total += $cost{ $left[0] } * (1 + $r + 1000 * $c);
    }
}

print "Part 1: $total\n";

my $n = $h * $w;
my @wall  = map { substr($grid[int($_ / $w)], $_ % $w, 1) eq '#' ? 1 : 0 } 0 .. $n - 1;
my $cells = grep { !$_ } @wall;

my @edge    = (-1) x (2 * $n);
my @partner = (0 .. $n - 1);
my ($on_total, $closed) = (0, 0);
my @trail;
my @queue;

sub edge_id {
    my ($i, $dir) = @_;
    my ($r, $c) = (int($i / $w), $i % $w);
    my ($e, $other);
    if    ($dir == $U && $r > 0)      { ($e, $other) = ($n + $i - $w, $i - $w) }
    elsif ($dir == $D && $r + 1 < $h) { ($e, $other) = ($n + $i, $i + $w) }
    elsif ($dir == $L && $c > 0)      { ($e, $other) = ($i - 1, $i - 1) }
    elsif ($dir == $R && $c + 1 < $w) { ($e, $other) = ($i, $i + 1) }
    else  { return undef }
    return $wall[$other] ? undef : $e;
}

sub ends {
    my ($e) = @_;
    return $e < $n ? ($e, $e + 1) : ($e - $n, $e - $n + $w);
}

sub set_edge {
    my ($e, $val) = @_;
    return $edge[$e] == $val if $edge[$e] != -1;

    push @trail, ['edge', $e];
    $edge[$e] = $val;
    my ($a, $b) = ends($e);
    push @queue, $a, $b;
    return 1 if $val == 0;

    push @trail, ['count', $on_total, $closed];
    $on_total++;
    my ($ea, $eb) = ($partner[$a], $partner[$b]);
    if ($ea == $b) {
        $closed = 1;
        return $on_total == $cells;
    }
    push @trail, ['partner', $ea, $partner[$ea]], ['partner', $eb, $partner[$eb]];
    $partner[$ea] = $eb;
    $partner[$eb] = $ea;

    if ($on_total + 1 < $cells) {
        for my $dir ($U, $R, $D, $L) {
            my $e2 = edge_id($ea, $dir);
            next unless defined $e2 && $e2 != $e;
            my ($x, $y) = ends($e2);
            next unless $x == $eb || $y == $eb;
            return 0 unless set_edge($e2, 0);
        }
    }
    return 1;
}

sub look {
    my ($i) = @_;
    my ($on, @unknown) = (0);
    for my $dir ($U, $R, $D, $L) {
        my $e = edge_id($i, $dir);
        next unless defined $e;
        if    ($edge[$e] == 1)  { $on++ }
        elsif ($edge[$e] == -1) { push @unknown, $e }
    }
    return ($on, @unknown);
}

sub propagate {
    while (@queue) {
        my ($on, @unknown) = look(pop @queue);
        return 0 if $on > 2 || $on + @unknown < 2;
        my $val = $on == 2 ? 0 : $on + @unknown == 2 ? 1 : next;
        for my $e (@unknown) {
            return 0 unless set_edge($e, $val);
        }
    }
    return 1;
}

sub undo_to {
    my ($mark) = @_;
    while (@trail > $mark) {
        my ($type, @v) = @{ pop @trail };
        if    ($type eq 'edge')    { $edge[$v[0]] = -1 }
        elsif ($type eq 'partner') { $partner[$v[0]] = $v[1] }
        else                       { ($on_total, $closed) = @v }
    }
    @queue = ();
}

sub pick {
    my ($best, $best_e);
    for my $i (0 .. $n - 1) {
        next if $wall[$i];
        my ($on, @unknown) = look($i);
        next unless @unknown;
        my $score = ($on == 1 ? 0 : 10) + @unknown;
        if (!defined $best || $score < $best) {
            ($best, $best_e) = ($score, $unknown[0]);
            last if $score == 2;
        }
    }
    return $best_e;
}

sub solve {
    return 0 unless propagate();
    return 1 if $closed;
    my $e = pick() // return 0;
    for my $val (1, 0) {
        my $mark = @trail;
        return 1 if set_edge($e, $val) && solve();
        undo_to($mark);
    }
    return 0;
}

for my $i (0 .. $n - 1) {
    my $ch = substr($grid[int($i / $w)], $i % $w, 1);
    next unless exists $shape{$ch};
    for my $dir ($U, $R, $D, $L) {
        my $val = ($shape{$ch} & $dir) ? 1 : 0;
        my $e = edge_id($i, $dir);
        if (defined $e) { set_edge($e, $val) or die "contradiction in input\n" }
        else            { die "trace points at a wall\n" if $val }
    }
}

@queue = grep { !$wall[$_] } 0 .. $n - 1;
solve() or die "no solution\n";

my %by_mask = map { $shape{$_} => $_ } @shapes;
my $total2 = 0;
for my $i (0 .. $n - 1) {
    next if $wall[$i];
    my $mask = 0;
    for my $dir ($U, $R, $D, $L) {
        my $e = edge_id($i, $dir);
        $mask |= $dir if defined $e && $edge[$e] == 1;
    }
    $total2 += $cost{ $by_mask{$mask} } * (1 + int($i / $w) + 1000 * ($i % $w));
}

print "Part 2: $total2\n";
