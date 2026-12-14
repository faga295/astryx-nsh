import { mount, View } from "nsh";
import { Card, Grid, GridSpan, Heading, Text, VStack } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Grid columns={3} gap={2} width={440} maxWidth="100%">
      <GridSpan columns="full">
        <Card variant="muted">
          <VStack gap={1}>
            <Heading level={4}>Full-width banner</Heading>
            <Text type="supporting" color="secondary">
              columns="full"
            </Text>
          </VStack>
        </Card>
      </GridSpan>

      <GridSpan rows={2}>
        <Card height="100%">
          <VStack gap={1}>
            <Heading level={5}>Tall tile</Heading>
            <Text type="supporting" color="secondary">
              rows={2}
            </Text>
          </VStack>
        </Card>
      </GridSpan>

      <GridSpan columns={2}>
        <Card>
          <VStack gap={1}>
            <Heading level={5}>Wide tile</Heading>
            <Text type="supporting" color="secondary">
              columns={2}
            </Text>
          </VStack>
        </Card>
      </GridSpan>

      <Card>
        <Text type="body">Cell 1</Text>
      </Card>
      <Card>
        <Text type="body">Cell 2</Text>
      </Card>
    </Grid>
  </View>
));
