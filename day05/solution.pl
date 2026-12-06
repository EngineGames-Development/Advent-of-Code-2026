use strict;
use warnings;

my @buttons = (
    ['mul', 7],
    ['mul', 9],
    ['bksp'],
    ['replace', 0, 9],
    ['div', 3],
    ['replace', 1, 9],
    ['oct'],
    ['append', 3],
    ['append', 5],
);

sub apply {
    my ($value, $button) = @_;
    my ($op, @args) = @$button;

    return $value * 10 + $args[0] if $op eq 'append';
    return $value * $args[0] if $op eq 'mul';
    return int($value / $args[0]) if $op eq 'div';

    if ($op eq 'replace') {
        my ($a, $b) = @args;
        my $str = "$value";
        $str =~ s/\Q$a\E/$b/g;
        return int($str);
    }

    return oct(sprintf("%o", $value)) if $op eq 'oct';
    return int($value / 10) if $op eq 'bksp';

    return $value;
}

my %reachable = (0 => 1);
my %current = (0 => 1);

for (1..3) {
    my %next;

    for my $value (keys %current) {
        for my $button (@buttons) {
            $next{apply($value, $button)} = 1;
        }
    }

    @reachable{keys %next} = (1) x scalar(keys %next);
    %current = %next;
}

my $part1 = 0;
$part1 += $_ for keys %reachable;

print "Part One:\n";
print "Numbers: ", scalar(keys %reachable), "\n";
print "Sum: $part1\n";

%reachable = (0 => 1);

my @queue = (0);
my $head = 0;

while ($head < @queue) {
    my $value = $queue[$head++];

    for my $button (@buttons) {
        my $result = apply($value, $button);
        $result = $value if $result > 9999;

        unless ($reachable{$result}) {
            $reachable{$result} = 1;
            push @queue, $result;
        }
    }
}

my $part2 = 0;
$part2 += $_ for keys %reachable;

print "\nPart Two:\n";
print "Numbers: ", scalar(keys %reachable), "\n";
print "Sum: $part2\n";
