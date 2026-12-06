use strict;
use warnings;

sub bfs {
    my ($start, $graph, $max_id) = @_;

    my @dist = (-1) x ($max_id + 1);
    my @queue = ($start);
    my $head = 0;

    $dist[$start] = 0;

    while ($head < @queue) {
        my $u = $queue[$head++];

        for my $v (keys %{$graph->{$u}}) {
            next if $dist[$v] != -1;

            $dist[$v] = $dist[$u] + 1;
            push @queue, $v;
        }
    }

    return \@dist;
}

sub transform {
    my ($t, $x, $y) = @_;

    return ($x, $y)    if $t == 0;
    return ($x, -$y)   if $t == 1;
    return (-$x, $y)   if $t == 2;
    return (-$x, -$y)  if $t == 3;
    return ($y, $x)    if $t == 4;
    return ($y, -$x)   if $t == 5;
    return (-$y, $x)   if $t == 6;
    return (-$y, -$x);
}

sub coordinate {
    my ($id, $da, $db, $dc, $side) = @_;

    my $x = ($da->[$id] - $db->[$id] + $side) / 2;
    my $y = ($da->[$id] - $dc->[$id] + $side) / 2;

    return ($x, $y);
}

my %graph;
my %present;
my $max_id = 0;

while (<>) {
    chomp;

    next unless /^(\d+)-([\d,]+)$/;

    my ($u, $neighbors) = ($1, $2);

    $present{$u} = 1;
    $max_id = $u if $u > $max_id;

    for my $v (split /,/, $neighbors) {
        $graph{$u}{$v} = 1;
        $graph{$v}{$u} = 1;

        $present{$v} = 1;
        $max_id = $v if $v > $max_id;
    }
}

my @corners = sort { $a <=> $b }
    grep {
        scalar(keys %{$graph{$_}}) == 2
    }
    keys %present;

die "Expected exactly four corners\n"
    unless @corners == 4;

my @distances = map {
    bfs($_, \%graph, $max_id)
} @corners;

my $side = 0;

for my $corner (@corners) {
    my $distance = $distances[0][$corner];
    $side = $distance if $distance > $side;
}

$side /= 2;

my $opposite;

for my $i (1 .. 3) {
    if ($distances[0][$corners[$i]] == 2 * $side) {
        $opposite = $i;
        last;
    }
}

die "Could not identify opposite corner\n"
    unless defined $opposite;

my @adjacent = grep {
    $_ != $opposite
} (1 .. 3);

my $da = $distances[0];
my $db = $distances[$adjacent[0]];
my $dc = $distances[$adjacent[1]];

my $part_one;

for my $id (0 .. $max_id) {
    next unless $present{$id};

    my $valid = 1;

    for my $i (0 .. 3) {
        if ($distances[$i][$id] != $side) {
            $valid = 0;
            last;
        }
    }

    if ($valid) {
        $part_one = $id;
        last;
    }
}

die "Part One solution not found\n"
    unless defined $part_one;

print "Part One: $part_one\n";

my ($x1, $y1) = coordinate(1, $da, $db, $dc, $side);
my ($x2, $y2) = coordinate(2, $da, $db, $dc, $side);
my ($x3, $y3) = coordinate(3, $da, $db, $dc, $side);

my ($x2026, $y2026) = coordinate(
    2026,
    $da,
    $db,
    $dc,
    $side
);

my @targets = (
    [47, 30],
    [29, 59],
    [56, 35]
);

my $answer;

for my $t (0 .. 7) {
    my ($q1x, $q1y) = transform($t, $x1, $y1);
    my ($q2x, $q2y) = transform($t, $x2, $y2);
    my ($q3x, $q3y) = transform($t, $x3, $y3);

    next unless $q2x - $q1x == $targets[1][0] - $targets[0][0];
    next unless $q2y - $q1y == $targets[1][1] - $targets[0][1];
    next unless $q3x - $q1x == $targets[2][0] - $targets[0][0];
    next unless $q3y - $q1y == $targets[2][1] - $targets[0][1];

    my $tx = $targets[0][0] - $q1x;
    my $ty = $targets[0][1] - $q1y;

    my ($qx, $qy) = transform($t, $x2026, $y2026);

    $answer = [$qx + $tx, $qy + $ty];
    last;
}

die "Could not determine grid orientation\n"
    unless defined $answer;

print "Part Two: $answer->[0],$answer->[1]\n";
