use strict;
use warnings;

my @instructions;
my %names;

open my $fh, '<', 'input.txt' or die $!;

while (my $line = <$fh>) {
    chomp $line;

    if ($line =~ /^(\w+) is at (-?\d+),(-?\d+)$/) {
        my ($name, $x, $y) = ($1, $2, $3);

        push @instructions, ['at', $name, $x, $y];
        $names{$name} = 1;
    }
    elsif ($line =~ /^(\w+) is ([+-]?\d+),([+-]?\d+) from (\w+)$/) {
        my ($name, $dx, $dy, $base) = ($1, $2, $3, $4);

        push @instructions, ['offset', $name, $base, $dx, $dy];
        $names{$name} = $names{$base} = 1;
    }
    elsif ($line =~ /^(\w+) is between (\w+) and (\w+)$/) {
        my ($name, $a, $b) = ($1, $2, $3);

        push @instructions, ['between', $name, $a, $b];
        $names{$name} = $names{$a} = $names{$b} = 1;
    }
}

close $fh;

my @names = sort keys %names;
my %idx;

for my $i (0 .. $#names) {
    $idx{$names[$i]} = $i;
}

my $n = scalar @names;

my @equations;

for my $inst (@instructions) {
    my ($type, @v) = @$inst;

    if ($type eq 'at') {
        my ($name, $x, $y) = @v;

        push @equations, {
            terms => [[$idx{$name}, 1]],
            bx => $x,
            by => $y
        };
    }
    elsif ($type eq 'offset') {
        my ($name, $base, $dx, $dy) = @v;

        push @equations, {
            terms => [
                [$idx{$name}, 1],
                [$idx{$base}, -1]
            ],
            bx => $dx,
            by => $dy
        };
    }
    elsif ($type eq 'between') {
        my ($name, $a, $b) = @v;

        push @equations, {
            terms => [
                [$idx{$name}, 2],
                [$idx{$a}, -1],
                [$idx{$b}, -1]
            ],
            bx => 0,
            by => 0
        };
    }
}

sub solve {
    my ($axis) = @_;

    my @rhs = map { 0 } 1 .. $n;

    for my $e (@equations) {
        my $b = $axis eq 'x' ? $e->{bx} : $e->{by};

        for my $term (@{$e->{terms}}) {
            my ($i, $c) = @$term;
            $rhs[$i] += $c * $b;
        }
    }

    my @x = map { 0 } 1 .. $n;
    my @r = @rhs;
    my @p = @r;

    my $rr = 0;
    $rr += $_ * $_ for @r;

    my $initial = sqrt($rr);

    for (1 .. 20000) {
        my @ap = map { 0 } 1 .. $n;

        # A-transpose * A * p
        for my $e (@equations) {
            my $t = 0;

            for my $term (@{$e->{terms}}) {
                my ($i, $c) = @$term;
                $t += $c * $p[$i];
            }

            for my $term (@{$e->{terms}}) {
                my ($i, $c) = @$term;
                $ap[$i] += $c * $t;
            }
        }

        my $denom = 0;

        for my $i (0 .. $n - 1) {
            $denom += $p[$i] * $ap[$i];
        }

        last if abs($denom) < 1e-30;

        my $alpha = $rr / $denom;

        for my $i (0 .. $n - 1) {
            $x[$i] += $alpha * $p[$i];
            $r[$i] -= $alpha * $ap[$i];
        }

        my $next_rr = 0;
        $next_rr += $_ * $_ for @r;

        last if sqrt($next_rr) < 1e-10 * $initial;

        my $beta = $next_rr / $rr;

        for my $i (0 .. $n - 1) {
            $p[$i] = $r[$i] + $beta * $p[$i];
        }

        $rr = $next_rr;
    }

    return \@x;
}

my $xs = solve('x');
my $ys = solve('y');

for my $target ('SHOVEL', 'X') {
    my $i = $idx{$target};

    printf "%s: %.0f,%.0f\n",
        $target, $xs->[$i], $ys->[$i];
}

